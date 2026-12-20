// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-optimization-reducer.h

use crate::include::v8_internal::{kSmiTag, kSmiTagMask};
use crate::lib::__math::abs::{abs, abs_f64};
use crate::lib::__math::roots::sqrt;
use crate::lib::__math::rounding_functions::{__math_ceil_f32_c1fa4, floor, nearbyint, trunc};
use crate::lib::__math::traits::{isfinite, isfinite_f64, isnan, isnan_f64, isnormal, isnormal_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_BitfieldCheck_1_a8b03, __Cr_optional_15d95, __Cr_optional_695cf, optional_V_Word32,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::bits::{
    CountTrailingZeros64, CountTrailingZeros_usize_64, IsPowerOfTwo_usize, RotateLeft32, RotateLeft64, RotateRight32,
    RotateRight64, SignedAddOverflow32, SignedAddOverflow64, SignedDiv32, SignedDiv64, SignedMod32, SignedMod64,
    SignedMulHigh32, SignedMulHigh64, SignedMulOverflow32, SignedMulOverflow64, SignedSubOverflow32,
    SignedSubOverflow64, UnsignedDiv32, UnsignedDiv64, UnsignedMod32, UnsignedMod64, UnsignedMulHigh32,
    UnsignedMulHigh64, WhichPowerOfTwo_usize,
};
use crate::src::base::division_by_constant::{UnsignedDivisionByConstant_u32, UnsignedDivisionByConstant_usize};
use crate::src::base::flags::Flags;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::globals::{BranchHint, branch_hint, kSimd256Size};
use crate::src::compiler::common_operator::{DeoptimizeParameters, NegateBranchHint, TrapId};
use crate::src::compiler::globals::kMaxDoubleRepresentableInt64;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ObjectRef, OptionalRef_ArrowOperatorHelper, StringRef};
use crate::src::compiler::js_heap_broker::{TryMakeRef_HeapObject, TryMakeRef_Map_Tagged_Map, UnparkedScopeIfNeeded};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_2ea3, EmitProjectionReducer_c39a, GraphEmitter_2364, GraphEmitter_b0cf, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, ConstOrV_Word64_usize, EagerFrameState, Float, FloatWithBits, None_, OpIndex,
    OptionalOpIndex, OptionalV, Tuple_Word64_Word32, Tuple_Word_Word32, UntaggedUnion, V, V_AnyOrNone, V_Untagged,
    Word, Word32Pair, Word64Pair, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    BitfieldCheck, MachineOptimizationReducer, MachineOptimizationReducer_ReduceComparison_Lambda,
    MachineOptimizationReducer_ReduceSignedDiv_Lambda, MachineOptimizationReducer_ReduceUnsignedDiv_Lambda,
    signalling_nan_possible,
};
use crate::src::compiler::turboshaft::operation_matcher::{
    OperationMatcher, OptionMatch, ValueMatch, ValueMatch_Word32_1, ValueMatch_Word_0,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConstantOp, FloatBinopOp, FloatBinopOp_Kind,
    FloatUnaryOp, FloatUnaryOp_Kind, LoadOp_Kind, OpMaskT_ConstantOp_d798, OpMaskT_WordBinopOp_323b, Operation,
    OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind, SelectOp, SelectOp_Implementation, ShiftOp,
    ShiftOp_Kind, Simd256ConstantOp, SupportedOperations, SwitchOp_Case, TaggedBitcastOp, TaggedBitcastOp_Kind,
    Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind, WordBinopOp, WordBinopOp_Kind, WordUnaryOp_Kind,
    change_op_kind, comparison_op_kind, constant_op_kind, float_binop_op_kind, float_unary_op_kind, opcode_,
    overflow_checked_binop_op_kind, shift_op_kind, tagged_bitcast_op_kind, turboshaft_mask_4d841,
    turboshaft_mask_dc9b0, word64_add_sub128_binop_op_kind, word_binop_op_kind, word_unary_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    op_eq_MaybeRegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter_8c77, UniformReducerAdapter_cbd2};
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, all_of_3d57, multi_Kind_cbd3, op_eq, op_eq_62f8, op_eq_Kind_Kind_Kind_Kind, op_eq_ab0f,
    op_eq_any_of_Kind_Kind_Kind_Kind, op_eq_f8e0, op_eq_isize_i32_i32_i32, turboshaft_any_of_0a92f,
    turboshaft_any_of_2aecf, turboshaft_any_of_da08d,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducer_2c3b};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::{
    CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountPopulation_u32, CountPopulation_usize,
    CountTrailingZeros_isize_64, CountTrailingZeros_u32_32, IsPowerOfTwo_isize, IsPowerOfTwo_u32, ReverseBytes_u32,
    ReverseBytes_usize, Unsigned_isize, WhichPowerOfTwo_isize,
};
use crate::src::copies::base::division_by_constant::{SignedDivisionByConstant_i32, SignedDivisionByConstant_isize};
use crate::src::copies::lib::__optional::comparison::{op_eq_bool_bool_0, op_ne_bool_bool_0};
use crate::src::copies::lib::tuple::{__tuple_impl_42e2, __tuple_impl_b6ae, __tuple_impl_b8aa, __tuple_impl_dae1};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{DoubleToFloat32, DoubleToFloat32_NoInline, DoubleToInt32_NoInline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::{HeapObject, IsString_Tagged_HeapObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{Abs_isize, JSMax_f32, JSMax_f64, JSMin_f32, JSMin_f64, Modulo};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_edd0,
};
use rt::offset_of;

impl MachineOptimizationReducer<EmitProjectionReducer_2ea3> {
    #[inline]
    pub unsafe fn turboshaft_ctor_ef929(this: *mut Self) {
        EmitProjectionReducer_2ea3::turboshaft_ctor_94ea3(this as *mut EmitProjectionReducer_2ea3);
        (*this).broker =
            PipelineData::broker(Assembler_GraphVisitor_edd0::data(Self::Asm::<Assembler_GraphVisitor_edd0>(this)));
        (*this).matcher_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        (*this).ensure_deterministic_nan =
            PipelineData::is_wasm(Assembler_GraphVisitor_edd0::data(Self::Asm::<Assembler_GraphVisitor_edd0>(this)));
    }

    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn turboshaft_ReduceChange_V_Untagged_Kind_Assumption_RegisterRepresentati_8bee5(
        this: *mut Self,
        mut input: V_Untagged,
        kind: ChangeOp_Kind,
        assumption: ChangeOp_Assumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V_Untagged {
        if ShouldSkipOptimizationStep() {
            return V_Untagged::new_OpIndex(UniformReducerAdapter_cbd2::ReduceChange_V_Untagged_Kind_2269(
                this as *mut UniformReducerAdapter_cbd2,
                input,
                kind,
                assumption,
                from,
                to,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(from.base, WordRepresentation::Word32().base.base) {
            input = V_Untagged::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(
                this,
                V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(
                    input,
                )),
            ));
        }
        let mut value: usize = 0;
        if from.base.IsWord()
            && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input),
                WordRepresentation::new_RegisterRepresentation(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_Kind_cbd3(kind, from, to) {
                139 => {
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_isize_a1a16(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as i32 as isize,
                        ),
                    );
                }
                138 => {
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32 as usize,
                        ),
                    );
                }
                269 => return V_Untagged::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_2364>,
                >::turboshaft_Float32Constant_Float32_c6c5c(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Float32::FromBits(value as u32),
                )),
                413 => return V_Untagged::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_2364>,
                >::turboshaft_Float64Constant_Float64_0a0c8(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Float64::FromBits(value),
                )),
                390 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as i32 as f64,
                        ),
                    );
                }
                406 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as isize as f64,
                        ),
                    );
                }
                391 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32 as f64,
                        ),
                    );
                }
                28 => {
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32,
                        ),
                    );
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_)
                .MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Float32::get_scalar(&raw const value) as f64,
                    ),
                );
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value.get_bits(),
                    ),
                );
            }
        }
        let mut value = Float64::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float64().base)
            && (*(*this).matcher_)
                .MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float32().base)
            {
                return V_Untagged::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        DoubleToFloat32_NoInline(Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_usize_8400b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        base_bit_cast_T_144_2b5b3::<Float64, usize>(&raw const value),
                    ),
                );
            }
            if kind == change_op_kind::kSignedFloatTruncateOverflowToMin {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= kMaxDoubleRepresentableInt64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_isize_a1a16(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        ),
                    );
                }
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        ),
                    );
                }
            }
            if kind == change_op_kind::kJSFloatTruncate
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        DoubleToInt32_NoInline(Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if kind == change_op_kind::kExtractHighHalf {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        (value.get_bits() >> 32) as u32,
                    ),
                );
            }
            if kind == change_op_kind::kExtractLowHalf {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value.get_bits() as u32,
                    ),
                );
            }
        }
        let mut value = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_)
                .MatchFloat32Constant(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value as f64,
                    ),
                );
            }
        }
        let input_op = (*(*this).matcher_).Get(V_AnyOrNone::new_T::<UntaggedUnion<Word, Float>>(input));
        let change_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            ChangeOp,
            { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a },
        >(input_op);
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, to.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, from.base)
                && ChangeOp::IsReversibleBy(change_op, kind, signalling_nan_possible)
            {
                return ChangeOp::input::<UntaggedUnion<Word, Float>>(change_op);
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_cbd2::ReduceChange_V_Untagged_Kind_2269(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            kind,
            assumption,
            from,
            to,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_9ecb5(
        this: *mut Self,
        hi_word32: V<WordWithBits<32>>,
        lo_word32: V<WordWithBits<32>>,
    ) -> V<FloatWithBits<64>> {
        if ShouldSkipOptimizationStep() {
            return V::<FloatWithBits<64>>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_V_Word32_V_Word32_147_7782a(this as *mut UniformReducerAdapter_cbd2, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher_)
            .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(hi_word32), &raw mut hi)
            && (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                base_bit_cast_T_144_2b5b3::<usize, f64>(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V::<FloatWithBits<64>>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_V_Word32_V_Word32_147_7782a(this as *mut UniformReducerAdapter_cbd2, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTaggedBitcast_V_Any_RegisterRepresentation_RegisterRepresenta_e17cf(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> V<Any> {
        if ShouldSkipOptimizationStep() {
            return V::<Any>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTaggedBitcast_V_Any_93b0(
                this as *mut UniformReducerAdapter_cbd2,
                input,
                from,
                to,
                kind,
            ));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(V_AnyOrNone::new_T::<Any>(input));
        if !input_bitcast.is_null() {
            if op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::WordPtr(),
            ) && op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::Tagged(),
            ) {
                return V::<Any>::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(V_AnyOrNone::new_T::<Any>(input));
        if !input_bitcast.is_null()
            && to.base.IsWord()
            && (kind == tagged_bitcast_op_kind::kSmi || (*input_bitcast).kind == tagged_bitcast_op_kind::kSmi)
        {
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, to.base) {
                return V::<Any>::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, RegisterRepresentation::Word32().base) {
                return V::<Any>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_dac0f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(TaggedBitcastOp::input(input_bitcast))));
            }
            return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_7b9c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(TaggedBitcastOp::input(input_bitcast))));
        }
        // Try to constant-fold TaggedBitcast from Word Constant to Word.
        if to.base.IsWord() {
            let cst = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                V_AnyOrNone::new_T::<Any>(input),
            );
            if !cst.is_null() {
                if (*cst).kind == constant_op_kind::kWord32 || (*cst).kind == constant_op_kind::kWord64 {
                    if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                        return V::<Any>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
            V_AnyOrNone::new_T::<Any>(input),
        );
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::IsIntegral(cst)
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Tagged().base)
            {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if (ConstantOp::integral(cst) as u32 as isize & kSmiTagMask) == kSmiTag as isize {
                    return V::<Any>::new_T::<Smi>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_SmiConstant_Tagged_Smi_b0291(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            Tagged_Smi::new_usize(ConstantOp::integral(cst)),
                        ),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if (*cst).kind == constant_op_kind::kSmi {
                if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word32().base) {
                    return V::<Any>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::smi(cst).base.ptr() as u32,
                        ),
                    );
                } else if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                    return V::<Any>::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::smi(cst).base.ptr(),
                        ),
                    );
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTaggedBitcast_V_Any_93b0(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            from,
            to,
            kind,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_3f7f6(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if ShouldSkipOptimizationStep() {
            return V::<Float>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_21d6d(this as *mut UniformReducerAdapter_cbd2, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(input), &raw mut f32_k)
        {
            let mut result = 0.0f32;
            match kind {
                float_unary_op_kind::kAbs => {
                    result = abs(f32_k);
                }
                float_unary_op_kind::kNegate => {
                    result = -f32_k;
                }
                float_unary_op_kind::kSilenceNaN => {
                    result = f32_k;
                }
                float_unary_op_kind::kRoundDown => {
                    result = floor(f32_k);
                }
                float_unary_op_kind::kRoundUp => {
                    result = __math_ceil_f32_c1fa4(f32_k);
                }
                float_unary_op_kind::kRoundToZero => {
                    result = trunc(f32_k);
                }
                float_unary_op_kind::kRoundTiesEven => {
                    result = nearbyint(f32_k);
                }
                float_unary_op_kind::kLog => {
                    result = log(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSqrt => {
                    result = sqrt(f32_k);
                }
                float_unary_op_kind::kExp => {
                    result = exp(f32_k as f64) as f32;
                }
                float_unary_op_kind::kExpm1 => {
                    result = expm1(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSin => {
                    result = sin(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCos => {
                    result = cos(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSinh => {
                    result = sinh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCosh => {
                    result = cosh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAcos => {
                    result = acos(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAsin => {
                    result = asin(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAsinh => {
                    result = asinh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAcosh => {
                    result = acosh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kTan => {
                    result = tan(f32_k as f64) as f32;
                }
                float_unary_op_kind::kTanh => {
                    result = tanh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog2 => {
                    result = log2(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog10 => {
                    result = log10(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog1p => {
                    result = log1p(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCbrt => {
                    result = cbrt(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAtan => {
                    result = atan(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAtanh => {
                    result = atanh(f32_k as f64) as f32;
                }
                _ => {}
            }
            if !isnan(result) {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
                && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(input), &raw mut f64_k)
            {
                let mut result = 0.0f64;
                match kind {
                    float_unary_op_kind::kAbs => {
                        result = abs_f64(f64_k);
                    }
                    float_unary_op_kind::kNegate => {
                        result = -f64_k;
                    }
                    float_unary_op_kind::kSilenceNaN => {
                        result = f64_k;
                    }
                    float_unary_op_kind::kRoundDown => {
                        result = rt::math::floor(f64_k);
                    }
                    float_unary_op_kind::kRoundUp => {
                        result = rt::math::ceil(f64_k);
                    }
                    float_unary_op_kind::kRoundToZero => {
                        result = rt::math::trunc(f64_k);
                    }
                    float_unary_op_kind::kRoundTiesEven => {
                        result = rt::math::nearbyint(f64_k);
                    }
                    float_unary_op_kind::kLog => {
                        result = log(f64_k);
                    }
                    float_unary_op_kind::kSqrt => {
                        result = rt::math::sqrt(f64_k);
                    }
                    float_unary_op_kind::kExp => {
                        result = exp(f64_k);
                    }
                    float_unary_op_kind::kExpm1 => {
                        result = expm1(f64_k);
                    }
                    float_unary_op_kind::kSin => {
                        result = sin(f64_k);
                    }
                    float_unary_op_kind::kCos => {
                        result = cos(f64_k);
                    }
                    float_unary_op_kind::kSinh => {
                        result = sinh(f64_k);
                    }
                    float_unary_op_kind::kCosh => {
                        result = cosh(f64_k);
                    }
                    float_unary_op_kind::kAcos => {
                        result = acos(f64_k);
                    }
                    float_unary_op_kind::kAsin => {
                        result = asin(f64_k);
                    }
                    float_unary_op_kind::kAsinh => {
                        result = asinh(f64_k);
                    }
                    float_unary_op_kind::kAcosh => {
                        result = acosh(f64_k);
                    }
                    float_unary_op_kind::kTan => {
                        result = tan(f64_k);
                    }
                    float_unary_op_kind::kTanh => {
                        result = tanh(f64_k);
                    }
                    float_unary_op_kind::kLog2 => {
                        result = log2(f64_k);
                    }
                    float_unary_op_kind::kLog10 => {
                        result = log10(f64_k);
                    }
                    float_unary_op_kind::kLog1p => {
                        result = log1p(f64_k);
                    }
                    float_unary_op_kind::kCbrt => {
                        result = cbrt(f64_k);
                    }
                    float_unary_op_kind::kAtan => {
                        result = atan(f64_k);
                    }
                    float_unary_op_kind::kAtanh => {
                        result = atanh(f64_k);
                    }
                    _ => {}
                }
                if !isnan_f64(result) {
                    return V::<Float>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter_2364>,
                    >::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V::<Float>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter_2364>,
                    >::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f64::NAN,
                    ));
                }
            }
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_21d6d(this as *mut UniformReducerAdapter_cbd2, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_f8d9e(
        this: *mut Self,
        mut input: V<Word>,
        kind: WordUnaryOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_V_Word_Kind_WordRepresentation_147_003f0(this as *mut UniformReducerAdapter_cbd2, input, kind, rep));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            input = Self::TryRemoveWord32ToWord64Conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<Word>(input), &raw mut w32_k)
        {
            match kind {
                word_unary_op_kind::kReverseBytes => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ReverseBytes_u32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kCountLeadingZeros => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountLeadingZeros_u32_32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kCountTrailingZeros => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountTrailingZeros_u32_32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kPopCount => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountPopulation_u32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kSignExtend8 => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w32_k as i8 as i32,
                        ),
                    );
                }
                word_unary_op_kind::kSignExtend16 => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w32_k as i16 as i32,
                        ),
                    );
                }
                _ => {}
            }
        } else {
            let mut w64_k: usize = 0;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base)
                && (*(*this).matcher_)
                    .MatchIntegralWord64Constant_usize_ptr(V::<Any>::new_T::<Word>(input), &raw mut w64_k)
            {
                match kind {
                    word_unary_op_kind::kReverseBytes => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ReverseBytes_usize(w64_k),
                        ));
                    }
                    word_unary_op_kind::kCountLeadingZeros => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountLeadingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kCountTrailingZeros => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountTrailingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kPopCount => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_usize_8400b(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountPopulation_usize(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend8 => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_isize_a1a16(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w64_k as i8 as isize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend16 => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word64Constant_isize_a1a16(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w64_k as i16 as isize,
                        ));
                    }
                    _ => {}
                }
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_V_Word_Kind_WordRepresentation_147_003f0(this as *mut UniformReducerAdapter_cbd2, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatBinop_V_Float_V_Float_Kind_FloatRepresentation_0cea8(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if ShouldSkipOptimizationStep() {
            return V::<Float>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceFloatBinop_V_Float_V_Float_3bb0(
                this as *mut UniformReducerAdapter_cbd2,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(lhs))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::turboshaft_ReduceFloatBinop_V_Float_V_Float_Kind_FloatRepresentation_0cea8(
                this, rhs, lhs, kind, rep,
            );
        }
        // constant folding
        let mut k1 = 0.0f32;
        let mut k2 = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k2)
        {
            let mut result = 0.0f32;
            match kind {
                float_binop_op_kind::kAdd => {
                    result = k1 + k2;
                }
                float_binop_op_kind::kMul => {
                    result = k1 * k2;
                }
                float_binop_op_kind::kSub => {
                    result = k1 - k2;
                }
                float_binop_op_kind::kMin => {
                    result = JSMin_f32(k1, k2);
                }
                float_binop_op_kind::kMax => {
                    result = JSMax_f32(k1, k2);
                }
                float_binop_op_kind::kDiv => {
                    result = k1 / k2;
                }
                float_binop_op_kind::kPower => {
                    result = pow(k1 as f64, k2 as f64) as f32;
                }
                float_binop_op_kind::kAtan2 => {
                    result = atan2(k1 as f64, k2 as f64) as f32;
                }
                float_binop_op_kind::kMod => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            if !isnan(result) {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
        }
        let mut k1 = 0.0f64;
        let mut k2 = 0.0f64;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
            && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k2)
        {
            let mut result = 0.0f64;
            match kind {
                float_binop_op_kind::kAdd => {
                    result = k1 + k2;
                }
                float_binop_op_kind::kMul => {
                    result = k1 * k2;
                }
                float_binop_op_kind::kSub => {
                    result = k1 - k2;
                }
                float_binop_op_kind::kMin => {
                    result = JSMin_f64(k1, k2);
                }
                float_binop_op_kind::kMax => {
                    result = JSMax_f64(k1, k2);
                }
                float_binop_op_kind::kDiv => {
                    result = k1 / k2;
                }
                float_binop_op_kind::kMod => {
                    result = Modulo(k1, k2);
                }
                float_binop_op_kind::kPower => {
                    result = pow(k1, k2);
                }
                float_binop_op_kind::kAtan2 => {
                    result = atan2(k1, k2);
                }
                _ => {}
            }
            if !isnan_f64(result) {
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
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
            // NaN <op> rhs  =>  NaN (except for Kind::kPower).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<Float>(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<Float>(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<Float>(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<Float>(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float64Constant_f64_947eb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(rhs))
        {
            if kind == float_binop_op_kind::kMul {
                // lhs * 1  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 2.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatAdd_V_Float_V_Float_FloatRepresentation_8d323(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f3352(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, rep);
                }
            }
            if kind == float_binop_op_kind::kDiv {
                // lhs / 1  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f3352(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && IsPowerOfTwo_usize(Double::new(k as f64).Significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_3bf4c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, recip as f64, rep)), rep);
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && IsPowerOfTwo_usize(Double::new(k).Significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_3bf4c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, recip, rep)), rep);
                        }
                    }
                }
            }
            if kind == float_binop_op_kind::kMod {
                // x % 0  =>  NaN
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0) {
                    return V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, f64::NAN, rep));
                }
            }
            if kind == float_binop_op_kind::kSub {
                // lhs - +0.0  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kAdd {
                // lhs + -0.0  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kPower {
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0)
                    || (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 1.0, rep));
                }
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_3bf4c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, lhs, rep);
                }
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let mut result = VariableReducer_2c3b::NewLoopInvariantVariable(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base,
                        rep.base.base,
                    );
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2364>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_19063(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_0a4cc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConditionWithHint::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatLessThanOrEqual_OpIndex_OpIndex_RegisterRepresentation_bc2df(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, -f64::INFINITY, rep), rep.base), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer_2c3b::turboshaft_SetVariable_Variable_OpIndex_5dfbb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, f64::INFINITY, rep));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_81735(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer_2c3b::turboshaft_SetVariable_Variable_OpIndex_5dfbb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatSqrt_V_Float_FloatRepresentation_32e44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatAdd_V_Float_V_Float_FloatRepresentation_8d323(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatConstant_f64_FloatRepresentation_4cd28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0.0, rep)), rep), rep).base);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_d6313(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::<Float>::new_OpIndex(VariableReducer_2c3b::GetVariable(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base,
                        result,
                    ));
                }
            }
        }
        if !signalling_nan_possible
            && kind == float_binop_op_kind::kSub
            && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::IsSupported(float_unary_op_kind::kRoundUp, rep)
                && (*(*this).matcher_).MatchFloatRoundDown(V::<Any>::new_T::<Float>(rhs), &raw mut a, rep)
                && (*(*this).matcher_).MatchFloatSub(V::<Any>::new_T::<Float>(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(b), -0.0)
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatRoundUp_V_Float_FloatRepresentation_fdf8a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f3352(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, rhs, rep);
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceFloatBinop_V_Float_V_Float_3bb0(
            this as *mut UniformReducerAdapter_cbd2,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_1d469(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordBinop_V_Word_V_Word_726a(
                this as *mut UniformReducerAdapter_cbd2,
                left,
                right,
                kind,
                rep,
            ));
        }
        let is_64 = op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base);
        if !is_64 {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
        {
            return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_1d469(
                this, right, left, kind, rep,
            );
        }
        // constant folding
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(left),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(right),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                word_binop_op_kind::kAdd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1.wrapping_add(k2), rep),
                word_binop_op_kind::kMul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1.wrapping_mul(k2), rep),
                word_binop_op_kind::kBitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1 & k2, rep),
                word_binop_op_kind::kBitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1 | k2, rep),
                word_binop_op_kind::kBitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1 ^ k2, rep),
                word_binop_op_kind::kSub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k1.wrapping_sub(k2), rep),
                word_binop_op_kind::kSignedMulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { SignedMulHigh64(k1 as isize, k2 as isize) } else { SignedMulHigh32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedMulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { UnsignedMulHigh64(k1, k2) } else { UnsignedMulHigh32(k1 as u32, k2 as u32) as usize }, rep),
                word_binop_op_kind::kSignedDiv => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { SignedDiv64(k1 as isize, k2 as isize) } else { SignedDiv32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedDiv => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { UnsignedDiv64(k1, k2) } else { UnsignedDiv32(k1 as u32, k2 as u32) as usize }, rep),
                word_binop_op_kind::kSignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { SignedMod64(k1 as isize, k2 as isize) } else { SignedMod32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, if is_64 { UnsignedMod64(k1, k2) } else { UnsignedMod32(k1 as u32, k2 as u32) as usize }, rep),
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kBitwiseAnd
            && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
        {
            let mut right_bitfield = BitfieldCheck::Detect(
                (*this).matcher_,
                Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)),
                right,
            );
            if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::Detect((*this).matcher_, Assembler_GraphVisitor_edd0::output_graph(Self::Asm::<Assembler_GraphVisitor_edd0>(this)), left);
                if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::TryCombine(__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut left_bitfield), *__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_deref_6b635(&raw mut right_bitfield));
                    if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const combined_bitfield) {
                        let mut source = (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).source;
                        if (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).truncate_from_64_bit {
                            source = V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_7b9c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast_T::<Word>(source))));
                        }
                        return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0a6c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ad18f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(source)), ConstOrV_Word32_u32::new((*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).mask))), ConstOrV_Word32_u32::new((*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).masked_value)));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {MatchIntegralWordConstant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut k1 = V::<Word>::new();
            if WordBinopOp::IsAssociative(kind)
                && OperationMatcher::MatchWordBinop_Word(
                    (*this).matcher_,
                    V::<Any>::new_T::<Word>(left),
                    ValueMatch_Word_0::new(&raw mut a),
                    ValueMatch_Word_0::new(&raw mut k1),
                    OptionMatch::<u8>::detail_new_T_ce95b(kind),
                    OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
                )
                && (*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(k1))
            {
                let mut k2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Word>(left))).saturated_use_count.Is(0) {
                    return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_1d469(
                        this,
                        a,
                        Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_1d469(
                            this, k1, k2, kind, rep,
                        ),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                word_binop_op_kind::kSub => {
                    // left - k  =>  left + -k
                    return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_1d469(this, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, right_value.wrapping_neg(), rep), word_binop_op_kind::kAdd, rep);
                }
                word_binop_op_kind::kAdd => {
                    // left + 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                }
                word_binop_op_kind::kBitwiseXor => {
                    // left ^ 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                    // left ^ 1  =>  left == 0  if left is 0 or 1
                    if right_value == 1 && Self::IsBit(this, left) {
                        return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0a6c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(left)), ConstOrV_Word32_u32::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::MatchBitwiseXor_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher_).MatchIntegralWordConstant(V::<Any>::new_T::<Word>(y), rep, &raw mut k)
                        && k == -1
                    {
                        return x;
                    }
                }
                word_binop_op_kind::kBitwiseOr => {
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
                    let mut k1: usize = 0;
                    let mut k2 = right_value;
                    if OperationMatcher::MatchBitwiseAnd_Word(
                        (*this).matcher_,
                        V::<Any>::new_T::<Word>(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                        V::<Any>::new_T::<Word>(y),
                        rep,
                        &raw mut k1,
                        std::ptr::null_mut::<isize>(),
                    ) && (k1 | k2) == rep.MaxUnsignedValue()
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseOr_V_Word_V_Word_WordRepresentation_5ebc4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, right, rep);
                    }
                }
                word_binop_op_kind::kMul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_edbf8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right_value) as u32), rep);
                    }
                }
                word_binop_op_kind::kBitwiseAnd => {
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
                        let left_ignore_extensions: V<Word> = if Self::IsWord32ConvertedToWord64(
                            this,
                            V::<Any>::new_T::<Word>(left),
                            std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
                        ) {
                            V::<Word>::new_T::<WordWithBits<32>>(
                                Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, left),
                            )
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::Word32(),
                        ) && a.base.op_eq(b.base)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if Self::IsBit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::TryMatchHeapObject(this, V::<Any>::new_T::<Word>(left), 0) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 1, rep);
                        } else if Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_dc9b0 },
                            { OpMaskT_ConstantOp_d798::turboshaft_value_a739c },
                        >(Assembler_GraphVisitor_edd0::Get(
                            Self::Asm::<Assembler_GraphVisitor_edd0>(this),
                            left.base,
                        )) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                        }
                    }
                    // asm.js often benefits from these transformations, to optimize out
                    // unnecessary memory access alignment masks. Conventions used in
                    // the comments below:
                    // x, y: arbitrary values
                    // K, L, M: arbitrary constants
                    // (-1 << K) == mask: the right-hand side of the bitwise AND.
                    if Self::IsNegativePowerOfTwo(right_value_signed) {
                        let mask = right_value;
                        let K = CountTrailingZeros64(mask) as i32;
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut L: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher_).MatchConstantLeftShift_Word(
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            rep,
                            &raw mut L,
                        ) && L >= K
                        {
                            return left;
                        }
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut L: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, right, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, L, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V::<Any>::new_T::<Word>(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(x2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V::<Any>::new_T::<Word>(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut K2: i32 = 0;
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V::<Any>::new_T::<Word>(x),
                                &raw mut x1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V::<Any>::new_T::<Word>(y),
                                &raw mut y1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, right, rep), y, rep);
                            }
                        } else if OperationMatcher::MatchWordMul_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut L: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return left;
                            }
                        }
                    }
                }
                word_binop_op_kind::kSignedDiv => {
                    return Self::turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_0e5da(
                        this,
                        left,
                        right_value_signed,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedDiv => {
                    return Self::turboshaft_ReduceUnsignedDiv_V_Word_usize_WordRepresentation_6eb2e(
                        this,
                        left,
                        right_value,
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if op_eq_isize_i32_i32_i32(
                        right_value_signed,
                        turboshaft_any_of_da08d::<i32, __tuple_impl_b6ae>::new(&0, &1, &-1),
                    ) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                    }
                    if right_value_signed != rep.MinSignedValue() {
                        right_value_signed = Abs_isize(right_value_signed) as isize;
                    }
                    // left % 2^n  =>  ((left + m) & (2^n - 1)) - m
                    // where m = (left >> bits-1) >>> bits-n
                    // This is a branch-free version of the following:
                    // left >= 0 ? left & (2^n - 1)
                    //           : ((left + (2^n - 1)) & (2^n - 1)) - (2^n - 1)
                    // Adding and subtracting (2^n - 1) before and after the bitwise-and
                    // keeps the result congruent modulo 2^n, but shifts the resulting
                    // value range to become -(2^n - 1) ... 0.
                    if IsPowerOfTwo_isize(right_value_signed) {
                        let bits = rep.base.base.bit_width() as u32;
                        let n = WhichPowerOfTwo_isize(right_value_signed) as u32;
                        let m = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_d8351(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(bits.wrapping_sub(1)), rep), ConstOrV_Word32_u32::new(bits.wrapping_sub(n)), rep);
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, m, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `IntDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordMul_V_Word_V_Word_WordRepresentation_7d2b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntDiv_V_Word_V_Word_WordRepresentation_fb0b8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, right, rep), right, rep), rep);
                }
                word_binop_op_kind::kUnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `UintDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordMul_V_Word_V_Word_WordRepresentation_7d2b4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, right, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_UintDiv_V_Word_V_Word_WordRepresentation_cb075(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, right, rep), rep), rep);
                }
                word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kAdd {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(zero))
            {
                y = right;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, y, x, rep);
            }
            // x + (0 - y) => x - y
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(zero))
            {
                x = left;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(left))
            && op_eq_any_of_Kind_Kind_Kind_Kind(
                kind,
                <turboshaft_any_of_0a92f<u8>>::new(
                    &word_binop_op_kind::kSignedDiv,
                    &word_binop_op_kind::kUnsignedDiv,
                    &word_binop_op_kind::kUnsignedMod,
                    &word_binop_op_kind::kSignedMod,
                ),
            )
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
        }
        if left.base.op_eq(right.base) {
            let mut x = left;
            match kind {
                // x & x  =>  x
                // x | x  =>  x
                word_binop_op_kind::kBitwiseAnd | word_binop_op_kind::kBitwiseOr => return x,
                // x ^ x  =>  0
                // x - x  =>  0
                // x % x  =>  0
                word_binop_op_kind::kBitwiseXor | word_binop_op_kind::kSub | word_binop_op_kind::kSignedMod | word_binop_op_kind::kUnsignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep),
                // x / x  =>  x != 0
                word_binop_op_kind::kSignedDiv | word_binop_op_kind::kUnsignedDiv => {
                    let mut zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0a6c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_4d609(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(left), V::<Any>::new_T::<Word>(zero), rep.base)), ConstOrV_Word32_u32::new(0));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ZeroExtendWord32ToRep_V_Word32_WordRepresentation_4e796(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, result, rep);
                }
                word_binop_op_kind::kAdd | word_binop_op_kind::kMul | word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        let mut ror =
            Self::turboshaft_TryReduceToRor_V_Word_V_Word_Kind_WordRepresentation_1f3b9(this, left, right, kind, rep);
        if ror.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<V<Word>>::__Cr_op_deref_67575(&raw mut ror);
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordBinop_V_Word_V_Word_726a(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TryReduceRorInTree_V_Word_V_Word_Kind_WordRepresentation_f818b(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> __Cr_optional_15d95<V<Word>> {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        let kMaxOperands: usize = 8;
        rt::local!(operands, base_SmallVector_fb147<OpIndex, 8>);
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(operands);
        let _operands = rt::guard(operands);
        rt::local!(worklist, base_SmallVector_fb147<OpIndex, 8>);
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(worklist);
        let _worklist = rt::guard(worklist);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(worklist, left.base);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(worklist, right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !<base_SmallVector_fb147<OpIndex, 8>>::empty(worklist)
            && <base_SmallVector_fb147<OpIndex, 8>>::size(operands) < kMaxOperands
        {
            let current_op = *<base_SmallVector_fb147<OpIndex, 8>>::back(worklist);
            <base_SmallVector_fb147<OpIndex, 8>>::base_pop_back_usize_7af63(worklist, 1);
            let binop = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<WordBinopOp, { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(V_AnyOrNone::new_OpIndex(current_op));
            if !binop.is_null() && (*binop).kind == kind {
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
                    worklist,
                    WordBinopOp::right_Word(binop).base,
                );
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
                    worklist,
                    WordBinopOp::left_Word(binop).base,
                );
            } else {
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(operands, current_op);
                let shift = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(current_op));
                if !shift.is_null() {
                    if (*shift).kind == shift_op_kind::kShiftLeft {
                        has_shl = true;
                    }
                    if (*shift).kind == shift_op_kind::kShiftRightLogical {
                        has_shr = true;
                    }
                }
            }
        }
        if !has_shl || !has_shr {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        if <base_SmallVector_fb147<OpIndex, 8>>::size(operands) <= 2 {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
            'next: {
                let op1 = *<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, i);
                let s1 = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
                    'next2: {
                        let op2 = *<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, j);
                        let s2 = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let shl_node: *const ShiftOp;
                        let shr_node: *const ShiftOp;
                        if (*s1).kind == shift_op_kind::kShiftLeft && (*s2).kind == shift_op_kind::kShiftRightLogical {
                            shl_node = s1;
                            shr_node = s2;
                        } else if (*s1).kind == shift_op_kind::kShiftRightLogical
                            && (*s2).kind == shift_op_kind::kShiftLeft
                        {
                            shl_node = s2;
                            shr_node = s1;
                        } else {
                            break 'next2;
                        }
                        if ShiftOp::left::<Word>(shl_node).base.op_ne(ShiftOp::left::<Word>(shr_node).base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_f748d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ShiftOp::left::<Word>(shl_node), ConstOrV_Word32_u32::new_Word32(ShiftOp::right(shr_node)), rep);
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_70f6d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, result, V::<Word>::new_OpIndex(*<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, k)), kind, rep);
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !<base_SmallVector_fb147<OpIndex, 8>>::empty(worklist) {
                                    result = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_70f6d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, result, V::<Word>::new_OpIndex(*<base_SmallVector_fb147<OpIndex, 8>>::back(worklist)), kind, rep);
                                    <base_SmallVector_fb147<OpIndex, 8>>::base_pop_back_usize_7af63(worklist, 1);
                                }
                                return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(result);
                            }
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn turboshaft_TryReduceToRor_V_Word_V_Word_Kind_WordRepresentation_1f3b9(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> __Cr_optional_15d95<V<Word>> {
        // Recognize rotation, we are matcher_.Matching and transforming as follows
        // (assuming kWord32, kWord64 is handled correspondingly):
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if 1 <= y < 32
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if 1 <= y < 32
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // an effective rotation amount of 0.

        if !op_eq(
            kind,
            <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                &word_binop_op_kind::kBitwiseOr,
                &word_binop_op_kind::kBitwiseXor,
            ),
        ) {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::turboshaft_TryReduceRorInTree_V_Word_V_Word_Kind_WordRepresentation_f818b(
            this, left, right, kind, rep,
        );
        if ror.__Cr_to_bool_const_b2e93() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Word>(left));
        if high.is_null() {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut low = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Word>(right));
        if low.is_null() {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        if (*low).kind == shift_op_kind::kShiftLeft {
            __Cr_swap_T_T_41_4e003::<*const ShiftOp>(&raw mut low, &raw mut high);
        }
        if (*high).kind != shift_op_kind::kShiftLeft || (*low).kind != shift_op_kind::kShiftRightLogical {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let x = ShiftOp::left::<Word>(high);
        if ShiftOp::left::<Word>(low).base.op_ne(x.base) {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(high)),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(low)),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) && k1.wrapping_add(k2) == rep.base.base.bit_width() as usize
            && k1 >= 0
            && k2 >= 0
        {
            if k1 == 0 || k2 == 0 {
                if kind == word_binop_op_kind::kBitwiseXor {
                    return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep));
                } else {
                    return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(x);
                }
            }
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_f748d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)), rep));
        }
        if kind == word_binop_op_kind::kBitwiseXor {
            // Can't guarantee that rotation amount is not 0.
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut a = V::<Word>::new();
        let mut b = V::<Word>::new();
        let mut k: usize = 0;
        if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_f748d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(b)), rep));
        } else if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_f748d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)), rep));
        }
        __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOverflowCheckedBinop_V_Word_V_Word_Kind_WordRepresentation_13a5a(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Tuple_Word_Word32> {
        if ShouldSkipOptimizationStep() {
            return V::<Tuple_Word_Word32>::new_OpIndex(
                UniformReducerAdapter_cbd2::ReduceOverflowCheckedBinop_V_Word_V_Word_1500(
                    this as *mut UniformReducerAdapter_cbd2,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if OverflowCheckedBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
        {
            return Self::turboshaft_ReduceOverflowCheckedBinop_V_Word_V_Word_Kind_WordRepresentation_13a5a(
                this, right, left, kind, rep,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // constant folding
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            let mut k1: i32 = 0;
            let mut k2: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut k2)
            {
                let mut overflow = false;
                let mut res: i32 = 0;
                match kind {
                    overflow_checked_binop_op_kind::kSignedAdd => {
                        overflow = SignedAddOverflow32(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedMul => {
                        overflow = SignedMulOverflow32(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedSub => {
                        overflow = SignedSubOverflow32(k1, k2, &raw mut res);
                    }
                    _ => {}
                }
                return V::<Tuple_Word_Word32>::new_T::<Word32Pair>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_2364>,
                >::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<
                    WordWithBits<32>,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        res,
                    ),
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        overflow as i32,
                    ),
                ));
            }
        } else {
            let mut k1: isize = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchIntegralWord64Constant(V::<Any>::new_T::<Word>(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord64Constant(V::<Any>::new_T::<Word>(right), &raw mut k2)
            {
                let mut overflow = false;
                let mut res: isize = 0;
                match kind {
                    overflow_checked_binop_op_kind::kSignedAdd => {
                        overflow = SignedAddOverflow64(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedMul => {
                        overflow = SignedMulOverflow64(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedSub => {
                        overflow = SignedSubOverflow64(k1, k2, &raw mut res);
                    }
                    _ => {}
                }
                return V::<Tuple_Word_Word32>::new_T::<Tuple_Word64_Word32>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<
                        WordWithBits<64>,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_isize_a1a16(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            res,
                        ),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if op_eq(
            kind,
            <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                &overflow_checked_binop_op_kind::kSignedAdd,
                &overflow_checked_binop_op_kind::kSignedSub,
            ),
        ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(right))
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<
                Word,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                left,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                ),
            );
        }
        if kind == overflow_checked_binop_op_kind::kSignedMul {
            let mut k: isize = 0;
            if (*(*this).matcher_).MatchIntegralWordConstant(V::<Any>::new_T::<Word>(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, false as i32));
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, false as i32));
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntSubCheckOverflow_V_Word_V_Word_WordRepresentation_c1ae1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), left, rep);
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntAddCheckOverflow_V_Word_V_Word_WordRepresentation_069f5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, left, rep);
                }
            }
        }
        if kind == overflow_checked_binop_op_kind::kSignedAdd && left.base.op_eq(right.base) {
            let mut amount: u16 = 0;
            // UntagSmi(x) + UntagSmi(x)  =>  (x, false)
            // (where UntagSmi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<WordWithBits<32>>(
                V::<Any>::new_T::<Word>(left),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::<Tuple_Word_Word32>::new_T::<Word32Pair>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_2364>,
                >::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<
                    WordWithBits<32>,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    x,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    ),
                ));
            }
            // t1 = UntagSmi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where UntagSmi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind: WordBinopOp_Kind = 0;
            let mut t1 = V::<WordWithBits<32>>::new();
            let mut tk = V::<WordWithBits<32>>::new();
            if OperationMatcher::MatchWordBinop_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(left),
                ValueMatch_Word32_1::new(&raw mut t1),
                ValueMatch_Word32_1::new(&raw mut tk),
                OptionMatch::<u8>::detail_new_T_a1719(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::detail_new_T_ce95b(WordRepresentation::Word32()),
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<WordWithBits<32>>(
                    V::<Any>::new_T::<WordWithBits<32>>(t1),
                    &raw mut x,
                    WordRepresentation::Word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher_)
                        .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            word_binop_op_kind::kBitwiseAnd
                            | word_binop_op_kind::kBitwiseOr
                            | word_binop_op_kind::kBitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_MakeTuple_T_V_Word32_4334_2089b::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_70f6d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(x), V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k << 1)), bitwise_op_kind, WordRepresentation::Word32()), AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::<Tuple_Word_Word32>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceOverflowCheckedBinop_V_Word_V_Word_1500(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWord64AddSub128Binop_V_Word64_V_Word64_V_Word64_V_Word64_Kind_c76b3(
        this: *mut Self,
        al: V<WordWithBits<64>>,
        ah: V<WordWithBits<64>>,
        bl: V<WordWithBits<64>>,
        bh: V<WordWithBits<64>>,
        kind: Word64AddSub128BinopOp_Kind,
    ) -> V<Word64Pair> {
        if ShouldSkipOptimizationStep() {
            return V::<Word64Pair>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWord64AddSub128Binop_V_Word64_dd86(
                this as *mut UniformReducerAdapter_cbd2,
                al,
                ah,
                bl,
                bh,
                kind,
            ));
        }
        if kind == word64_add_sub128_binop_op_kind::kAdd {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Add3_V_Word64_V_Word64_V_Word64_096b9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Add3_V_Word64_V_Word64_V_Word64_096b9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, al, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested));
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::<Word64Pair>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWord64AddSub128Binop_V_Word64_dd86(
            this as *mut UniformReducerAdapter_cbd2,
            al,
            ah,
            bl,
            bh,
            kind,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_1a825(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ShouldSkipOptimizationStep() {
            return V::<WordWithBits<32>>::new_OpIndex(
                UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
                    this as *mut UniformReducerAdapter_cbd2,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if kind == comparison_op_kind::kEqual {
            return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_60785(
                this, left, right, rep,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(left)));
            right =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(right)));
        }
        if left.base.op_eq(right.base)
            && !op_eq_62f8(
                rep,
                turboshaft_any_of_2aecf::<RegisterRepresentation, __tuple_impl_dae1>::new_RegisterRepresentation_ref(
                    &RegisterRepresentation::Float32(),
                    &RegisterRepresentation::Float64(),
                ),
            )
            && op_eq_any_of_Kind_Kind_Kind_Kind(
                kind,
                <turboshaft_any_of_0a92f<u8>>::new(
                    &comparison_op_kind::kUnsignedLessThanOrEqual,
                    &comparison_op_kind::kSignedLessThanOrEqual,
                    &comparison_op_kind::kUnsignedLessThan,
                    &comparison_op_kind::kSignedLessThan,
                ),
            )
        {
            match kind {
                comparison_op_kind::kEqual => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                comparison_op_kind::kUnsignedLessThanOrEqual | comparison_op_kind::kSignedLessThanOrEqual => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kSignedLessThan => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
                _ => {}
            }
        }
        // constant folding
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
        {
            match rep.value() {
                0 | 1 => {
                    if op_eq(
                        kind,
                        <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                            &comparison_op_kind::kSignedLessThan,
                            &comparison_op_kind::kSignedLessThanOrEqual,
                        ),
                    ) {
                        let mut k1: isize = 0;
                        let mut k2: isize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                        ) && (*(*this).matcher_).MatchIntegralWordConstant(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                        ) {
                            match kind {
                                comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 < k2) as i32),
                                comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 <= k2) as i32),
                                comparison_op_kind::kEqual | comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                                _ => {}
                            }
                        }
                    } else {
                        let mut k1: usize = 0;
                        let mut k2: usize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                comparison_op_kind::kUnsignedLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 < k2) as i32),
                                comparison_op_kind::kUnsignedLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 <= k2) as i32),
                                comparison_op_kind::kEqual | comparison_op_kind::kSignedLessThan | comparison_op_kind::kSignedLessThanOrEqual => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                                _ => {}
                            }
                        }
                    }
                }
                2 => {
                    let mut k1 = 0.0f32;
                    let mut k2 = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                        && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                    {
                        match kind {
                            comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_2364>,
                            >::turboshaft_Word32Constant_i32_35abd(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 < k2) as i32,
                            ),
                            comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_2364>,
                            >::turboshaft_Word32Constant_i32_35abd(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 <= k2) as i32,
                            ),
                            comparison_op_kind::kEqual
                            | comparison_op_kind::kUnsignedLessThan
                            | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                3 => {
                    let mut k1 = 0.0f64;
                    let mut k2 = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                        && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                    {
                        match kind {
                            comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_2364>,
                            >::turboshaft_Word32Constant_i32_35abd(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 < k2) as i32,
                            ),
                            comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_2364>,
                            >::turboshaft_Word32Constant_i32_35abd(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 <= k2) as i32,
                            ),
                            comparison_op_kind::kEqual
                            | comparison_op_kind::kUnsignedLessThan
                            | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, RegisterRepresentation::Float64().base)
            && Self::IsFloat32ConvertedToFloat64(this, left)
            && Self::IsFloat32ConvertedToFloat64(this, right)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Self::turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a10d4(this, V::<FloatWithBits<64>>::Cast_T::<Any>(left)).base, Self::turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a10d4(this, V::<FloatWithBits<64>>::Cast_T::<Any>(right)).base, kind, RegisterRepresentation::Float32());
        }
        if rep.base.IsWord() {
            let rep_w = WordRepresentation::new_RegisterRepresentation(rep);
            if kind == comparison_op_kind::kUnsignedLessThanOrEqual {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.MaxUnsignedValue()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_4d609(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep_w)), rep_w.base);
                }
            }
            if kind == comparison_op_kind::kUnsignedLessThan {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.MaxUnsignedValue()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut k1: u16 = 0;
            let mut k2: u16 = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                right,
                &raw mut y,
                rep_w,
                &raw mut k2,
            ) && k1 == k2
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x.base, y.base, kind, rep_w.base);
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word>::new();
            let mut k1: u16 = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(left))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w).base, kind, rep_w.base);
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                right,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(left, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(right))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w).base, x.base, kind, rep_w.base);
                }
            }
            // Map 64bit to 32bit comparisons.
            if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                let mut left_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                let mut right_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                    && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                {
                    if op_ne_bool_bool_0(&raw const left_sign_extended, &true)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let SetSigned =
                            MachineOptimizationReducer_ReduceComparison_Lambda::<EmitProjectionReducer_2ea3> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left))).base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right))).base, MachineOptimizationReducer_ReduceComparison_Lambda::<EmitProjectionReducer_2ea3>::call(&raw const SetSigned, kind, false), WordRepresentation::Word32().base);
                    } else if op_ne_bool_bool_0(&raw const left_sign_extended, &false)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_c823a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left))).base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right))).base, kind, WordRepresentation::Word32().base);
                    }
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceShift_V_Word_V_Word32_Kind_WordRepresentation_0e48b(
        this: *mut Self,
        mut left: V<Word>,
        right: V<WordWithBits<32>>,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceShift_V_Word_V_Word32_d3b5(
                this as *mut UniformReducerAdapter_cbd2,
                left,
                right,
                kind,
                rep,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut amount)
            {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros
                    | shift_op_kind::kShiftRightArithmetic
                    | shift_op_kind::kShiftRightLogical
                    | shift_op_kind::kShiftLeft => {
                        'case: {
                            'case2: {
                                'case3: {
                                    match kind {
                                        shift_op_kind::kShiftRightArithmeticShiftOutZeros => {}
                                        shift_op_kind::kShiftRightArithmetic => break 'case3,
                                        shift_op_kind::kShiftRightLogical => break 'case2,
                                        _ => break 'case,
                                    }
                                    if CountTrailingZeros_isize_64(c_signed) < amount {
                                        // This assumes that we never hoist operations to before their
                                        // original place in the control flow.
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Unreachable_3e84b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base);
                                        return V::<Word>::Invalid();
                                    }
                                }
                                match rep.value() {
                                    0 => return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (c_signed as i32).wrapping_shr(amount))),
                                    1 => return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word64Constant_isize_a1a16(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, c_signed.wrapping_shr(amount))),
                                    _ => {}
                                }
                            }
                            match rep.value() {
                                0 => {
                                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_2364>,
                                    >::turboshaft_Word32Constant_u32_1876b(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (c_unsigned as u32).wrapping_shr(amount),
                                    ));
                                }
                                1 => {
                                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_2364>,
                                    >::turboshaft_Word64Constant_usize_8400b(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        c_unsigned.wrapping_shr(amount),
                                    ));
                                }
                                _ => {}
                            }
                        }
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, c_unsigned.wrapping_shl(amount), rep);
                    }
                    shift_op_kind::kRotateRight | shift_op_kind::kRotateLeft => {
                        if kind == shift_op_kind::kRotateRight {
                            match rep.value() {
                                0 => {
                                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_2364>,
                                    >::turboshaft_Word32Constant_u32_1876b(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        RotateRight32(c_unsigned as u32, amount),
                                    ));
                                }
                                1 => {
                                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_2364>,
                                    >::turboshaft_Word64Constant_usize_8400b(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        RotateRight64(c_unsigned, amount as usize),
                                    ));
                                }
                                _ => {}
                            }
                        }
                        match rep.value() {
                            0 => {
                                return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_2364>,
                                >::turboshaft_Word32Constant_u32_1876b(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    RotateLeft32(c_unsigned as u32, amount),
                                ));
                            }
                            1 => {
                                return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_2364>,
                                >::turboshaft_Word64Constant_usize_8400b(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    RotateLeft64(c_unsigned, amount as usize),
                                ));
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher_)
            .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut amount)
            && 0 <= amount
            && amount < rep.base.base.bit_width() as i32
        {
            if amount == 0 {
                return left;
            }
            if kind == shift_op_kind::kShiftLeft {
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                let mut k: i32 = 0;
                let mut x = V::<Word>::new();
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmeticShiftOutZeros_V_Word_ConstOrV_Word32_u32_WordRepresentation_9e74f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_edbf8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(l.wrapping_sub(k) as u32), rep);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher_).MatchConstantRightShift::<Word>(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, rep.MaxUnsignedValue().wrapping_shl(k as u32), rep), rep);
                }
            }
            if op_eq(
                kind,
                <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    shift_op_kind::kShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::IsBit(this, x) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), x, rep);
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 8 && Self::IsInt8(this, x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 16 && Self::IsInt16(this, x) {
                        return x;
                    }
                }
            }
            // Fold consecutive right shifts of the same kind:
            //   (x >> a) >> b  =>  x >> (a + b)  if a + b < rep.bit_width()
            // For arithmetic shifts we also handle the
            // `kShiftRightArithmeticShiftOutZeros` variant: this kind requires that
            // the shifted-out bits are zero, which we cannot in general prove for a
            // composed shift. So if either input is plain `kShiftRightArithmetic`
            // we demote the result to plain `kShiftRightArithmetic`; only when both
            // inputs are `kShiftRightArithmeticShiftOutZeros` do we keep that kind.
            // Mixing logical and arithmetic shifts is unsafe (different sign
            // behaviour for the bits between `a` and `a+b`), so we only fold
            // logical+logical and arithmetic+arithmetic.
            if op_eq_Kind_Kind_Kind_Kind(
                kind,
                turboshaft_any_of_da08d::<ShiftOp_Kind, __tuple_impl_42e2>::new_Kind_ref(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    &shift_op_kind::kShiftRightLogical,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut inner_kind: ShiftOp_Kind = 0;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    &raw mut inner_kind,
                    &raw mut inner_rep,
                    &raw mut inner_amount,
                ) && op_eq_MaybeRegisterRepresentation(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.base.base.bit_width() as i32
                {
                    let inner_is_arith = inner_kind == shift_op_kind::kShiftRightArithmetic
                        || inner_kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    let outer_is_arith = kind == shift_op_kind::kShiftRightArithmetic
                        || kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    if inner_is_arith && outer_is_arith {
                        let combined_kind: ShiftOp_Kind = if inner_kind
                            == shift_op_kind::kShiftRightArithmeticShiftOutZeros
                            && kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros
                        {
                            shift_op_kind::kShiftRightArithmeticShiftOutZeros
                        } else {
                            shift_op_kind::kShiftRightArithmetic
                        };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_37d3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32), combined_kind, rep);
                    }
                    if inner_kind == shift_op_kind::kShiftRightLogical && kind == shift_op_kind::kShiftRightLogical {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_37d3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32), shift_op_kind::kShiftRightLogical, rep);
                    }
                    // Mixed logical/arithmetic: skip for safety.
                }
            }
        }
        // Drop an explicit mask of the shift amount when the machine instruction
        // masks it the same way anyway:  x << (y & 31)  =>  x << y.  Any mask that
        // keeps the low five bits works, not just 0x1f exactly: the extra bits it
        // leaves set are discarded by the machine's own masking.
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && SupportedOperations::word32_shift_is_safe()
        {
            let kShiftMask: usize = 31;
            let mut amount = V::<WordWithBits<32>>::new();
            let mut mask: usize = 0;
            if OperationMatcher::MatchBitwiseAndWithConstant_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::Word32(),
            ) && (mask & kShiftMask) == kShiftMask
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_37d3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new_Word32(amount), kind, rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceShift_V_Word_V_Word32_d3b5(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_OpIndex_Block_ptr_Block_ptr_BranchHint_0497b(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_OpIndex(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                        if_true
                    } else {
                        if_false
                    },
                );
                return V::<None_>::Invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            {
                rt::local!(new_condition, __Cr_optional_15d95<OpIndex>);
                __Cr_optional_15d95::<OpIndex>::ctor_V_Word32_0(
                    new_condition,
                    &mut Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_1baa2(
                        this,
                        V::<WordWithBits<32>>::new_OpIndex(condition),
                        &raw mut negated,
                    ),
                );
                if (*new_condition).__Cr_to_bool_const_b2e93() {
                    if negated {
                        __Cr_swap_T_T_41_4e003::<*mut Block>(&raw mut if_true, &raw mut if_false);
                        hint = NegateBranchHint(hint);
                    }
                    return BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_d6e0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(*__Cr_optional_15d95::<OpIndex>::__Cr_value_f7c19(new_condition)), if_true, if_false, hint);
                }
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceBranch_OpIndex_f07d(
            this as *mut UniformReducerAdapter_cbd2,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_a29fd(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() {
            return V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimizeIf_V_Word32_4734(
                this as *mut UniformReducerAdapter_cbd2,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
        if decision.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeParameters_ptr_a5430(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V::<None_>::Invalid();
        }
        let mut new_condition =
            Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_1baa2(this, condition, &raw mut negated);
        if new_condition.__Cr_to_bool_const_b2e93() {
            BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_d58d7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base, *optional_V_Word32::__Cr_value_f7c19(&raw mut new_condition), frame_state, negated, parameters)
        } else {
            V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimizeIf_V_Word32_4734(
                this as *mut UniformReducerAdapter_cbd2,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_ff936(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WasmTrap_OptionalV_EagerFrameState_TrapId_1bb82(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, frame_state, trap_id);
                }
                // `TrapIf` doesn't produce a value.
                return V::<None_>::Invalid();
            }
            let mut new_condition =
                Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_1baa2(this, condition, &raw mut negated);
            if new_condition.__Cr_to_bool_const_b2e93() {
                return BranchEliminationReducer::<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>::turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_f1ca2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base, *optional_V_Word32::__Cr_value_f7c19(&raw mut new_condition), frame_state, negated, trap_id);
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTrapIf_V_Word32_0df8(
            this as *mut UniformReducerAdapter_cbd2,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_83551(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(cond));
            if decision.__Cr_to_bool_const_b2e93() {
                return *if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                    &raw mut vtrue
                } else {
                    &raw mut vfalse
                };
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceSelect_V_Word32_V_Any_24a7(
            this as *mut UniformReducerAdapter_cbd2,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStaticAssert_V_Word32_i8_ptr_e3589(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        source: *const i8,
    ) -> V<None_> {
        'no_change: {
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V::<None_>::Invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_cbd2::turboshaft_ReduceStaticAssert_V_Word32_const_i8_ptr_V_Word32_i8_ptr_147_d0ab5(
                this as *mut UniformReducerAdapter_cbd2,
                condition,
                source,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_add5a(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: base_Vector_02473<SwitchOp_Case>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher_)
                .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*if_value).destination,
                        );
                        return V::<None_>::new();
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Goto_Block_ptr_f61c2(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    default_case,
                );
                return V::<None_>::new();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceSwitch_V_Word32_565f(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_a60e6(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if stored_rep.SizeInBytes() <= 4 {
                value = Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::new_OpIndex(value)).base;
            }
            index = OptionalOpIndex::new_OpIndex(Self::turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_2067a(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_Enum() {
                1 | 0 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_76693(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u8::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_76693(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u16::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_76693(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u32::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_4d841 }, { OpMaskT_WordBinopOp_323b::turboshaft_value_e86b7 }>(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base = (*(*this).matcher_).Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_17195(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::<None_>::Invalid();
            }
            return V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceStore_OpIndex_b496(
                this as *mut UniformReducerAdapter_cbd2,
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
        V::<None_>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceStore_OpIndex_b496(
            this as *mut UniformReducerAdapter_cbd2,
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
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_93c62(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_scale: u8,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::new_OpIndex(Self::turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_2067a(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base() && !index.base.valid() {
                    let mut left = V::<WordWithBits<64>>::new();
                    let mut right = V::<WordWithBits<64>>::new();
                    if OperationMatcher::MatchWordAdd_Word64(
                        (*this).matcher_,
                        V::<Any>::new_OpIndex(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::WordPtr(),
                    ) && Self::TryAdjustOffset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher_).Get(V_AnyOrNone::new_T::<WordWithBits<64>>(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base() && !kind.is_atomic() && !index.base.valid() {
                let base = (*(*this).matcher_)
                    .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                        V_AnyOrNone::new_OpIndex(base_idx),
                    );
                if !base.is_null()
                    && op_eq(
                        (*base).kind,
                        <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                            &constant_op_kind::kHeapObject,
                            &constant_op_kind::kCompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map_) && op_eq_ab0f(loaded_rep, turboshaft_any_of_2aecf::<MemoryRepresentation, __tuple_impl_b8aa>::new_MemoryRepresentation_ref(&MemoryRepresentation::TaggedPointer(), &MemoryRepresentation::AnyTagged())) {
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        if !(*this).broker.is_null() {
                            rt::local!(scope, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(scope, (*this).broker, true);
                            let _scope = rt::guard(scope);
                            let map = TryMakeRef_Map_Tagged_Map((*this).broker, HeapObject::map(ConstantOp::handle(base).internal_op_arrow_const_3ce6b().op_arrow()), <Flags<u32>>::base_new_fa6b1());
                            if Self::MapLoadCanBeConstantFolded(this, map) {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_HeapConstant_Map_Handle_Map_2471_89a05(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, MapRef::object(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(&mut map.compiler_op_arrow_const_e229c()))).base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String_, length_)
                        && crate::src::compiler::turboshaft::representations::op_eq(
                            loaded_rep,
                            MemoryRepresentation::Uint32(),
                        )
                    {
                        if !(*this).broker.is_null() {
                            rt::local!(scope, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(scope, (*this).broker, true);
                            let _scope_2 = rt::guard(scope);
                            let ref_ = TryMakeRef_HeapObject(
                                (*this).broker,
                                ConstantOp::handle(base),
                                <Flags<u32>>::base_new_fa6b1(),
                            );
                            if ref_.has_value()
                                && ObjectRef::IsString(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                                    &mut ref_.compiler_op_arrow_const_7a341(),
                                ) as *const ObjectRef)
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, StringRef::length(&ObjectRef::AsString(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(&mut ref_.compiler_op_arrow_const_7a341()) as *const ObjectRef))).base;
                            }
                        }
                    }
                    // TODO(dmercadier): consider constant-folding other accesses, in
                    // particular for constant objects (ie, if
                    // base->handle()->InReadOnlySpace() is true). We have to be a bit
                    // careful though, because loading could be invalid (since we could
                    // be in unreachable code). (all objects have a map, so loading the map
                    // should always be safe, regardless of whether we are generating
                    // unreachable code or not)
                }
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_4d841 }, { OpMaskT_WordBinopOp_323b::turboshaft_value_e86b7 }>(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base = (*(*this).matcher_).Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_7051b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter_cbd2::ReduceLoad_OpIndex_888e(
                this as *mut UniformReducerAdapter_cbd2,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapter_cbd2::ReduceLoad_OpIndex_888e(
            this as *mut UniformReducerAdapter_cbd2,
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
    pub unsafe fn turboshaft_ReduceSimd256Extract128Lane_V_Simd256_u8_8b3cf(
        this: *mut Self,
        input: V<WordWithBits<256>>,
        lane: u8,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let constant_input = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::turboshaft_opcode_643fe },
            >(Assembler_GraphVisitor_edd0::Get(
                Self::Asm::<Assembler_GraphVisitor_edd0>(this),
                input.base,
            ));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Simd128Constant_u8_ptr_3ccf8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, __Cr_array_b7f31::<u8, 32>::data_const(&raw const (*constant_input).value)),
                1 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Simd128Constant_u8_ptr_3ccf8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, __Cr_array_b7f31::<u8, 32>::op_index_const(&raw const (*constant_input).value, (kSimd256Size / 2) as usize)),
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        V::<WordWithBits<128>>::new_OpIndex(
            UniformReducerAdapter_cbd2::turboshaft_ReduceSimd256Extract128Lane_V_Simd256_u8_V_Simd256_u8_147_07a2f(
                this as *mut UniformReducerAdapter_cbd2,
                input,
                lane,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_60785(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if left.base.op_eq(right.base) && !rep.base.IsFloat() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                1,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(left)));
            right =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(right)));
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
        {
            return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_60785(
                this, right, left, rep,
            );
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
        {
            if (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
            {
                // k1 == k2  =>  k
                match rep.value() {
                    0 | 1 => {
                        let mut k1: usize = 0;
                        let mut k2: usize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            rt::local!(unparked, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(unparked, (*this).broker, true);
                            let _unparked = rt::guard(unparked);
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (o1.base.address() == o2.base.address()) as i32);
                        }
                    }
                    2 => {
                        let mut k1 = 0.0f32;
                        let mut k2 = 0.0f32;
                        if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                    }
                    3 => {
                        let mut k1 = 0.0f64;
                        let mut k2 = 0.0f64;
                        if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                    }
                    4 => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            rt::local!(unparked, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(unparked, (*this).broker, true);
                            let _unparked_2 = rt::guard(unparked);
                            if IsString_Tagged_HeapObject(o1.internal_op_deref_const_34859())
                                && IsString_Tagged_HeapObject(o2.internal_op_deref_const_34859())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 1);
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (o1.base.address() == o2.base.address()) as i32);
                        }
                        if (Self::TryMatchHeapObject(this, left, 0) && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_dc9b0 }, { OpMaskT_ConstantOp_d798::turboshaft_value_a739c }>(V_AnyOrNone::new_T::<Any>(right))) || (Self::TryMatchHeapObject(this, right, 0) && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_dc9b0 }, { OpMaskT_ConstantOp_d798::turboshaft_value_a739c }>(V_AnyOrNone::new_T::<Any>(left))) {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0);
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            if rep.base.IsWord() {
                let rep_w = WordRepresentation::new_RegisterRepresentation(rep);
                // x - y == 0  =>  x == y
                let mut x = V::<Word>::new();
                let mut y = V::<Word>::new();
                if OperationMatcher::MatchWordSub_Word((*this).matcher_, left, &raw mut x, &raw mut y, rep_w)
                    && (*(*this).matcher_).MatchZero(right)
                {
                    return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_60785(
                        this,
                        V::<Any>::new_T::<Word>(x),
                        V::<Any>::new_T::<Word>(y),
                        rep,
                    );
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V::<Word>::new();
                let mut x = V::<Word>::new();
                let mut mask_op = V::<Word>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::MatchBitwiseAnd_Word(
                    (*this).matcher_,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher_).MatchConstantRightShift::<Word>(
                    V::<Any>::new_T::<Word>(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    V::<Any>::new_T::<Word>(mask_op),
                    rep_w,
                    &raw mut mask,
                    std::ptr::null_mut::<isize>(),
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && mask <= rep.base.MaxUnsignedValue().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.MaxUnsignedValue().wrapping_shr(shift_amount as u32)
                {
                    return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_60785(this, V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_c0f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, mask.wrapping_shl(shift_amount as u32), rep_w), rep_w)), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, k.wrapping_shl(shift_amount as u32), rep_w)), rep_w.base);
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V::<Word>::new();
                let mut k1: u16 = 0;
                let mut k2: isize = 0;
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut k1,
                ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                    && Self::CountLeadingSignBits(k2, rep_w) > k1
                    && (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(left))).saturated_use_count.Is(0)
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_4d609(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(x), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w)), rep_w.base);
                }
                // Map 64bit to 32bit equals.
                if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                    let mut left_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                    let mut right_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                    if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                        && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                    {
                        if op_eq_bool_bool_0(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_4d609(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, V::<Any>::new_T::<WordWithBits<32>>(Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left)))), V::<Any>::new_T::<WordWithBits<32>>(Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right)))), WordRepresentation::Word32().base);
                        }
                    }
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            comparison_op_kind::kEqual,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TryAdjustIndex_i32_OpIndex_ptr_Operation_ref_u8_d4f57(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(maybe_constant) {
            return false;
        }
        let constant = Operation::Cast_const::<ConstantOp>(maybe_constant);
        if op_ne_MaybeRegisterRepresentation((*constant).rep.base, WordRepresentation::WordPtr().base.base)
            || !ConstantOp::IsIntegral(constant)
        {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_index: isize = 0;
        if !SignedAddOverflow64(offset as isize, diff.wrapping_shl(element_scale as u32), &raw mut new_index) {
            *index = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntPtrConstant_isize_ba1ff(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                new_index,
            )
            .base;
            return true;
        }
        false
    }

    /// Fold away operations in the computation of `index` while preserving the
    /// value of `(index << element_scale) + offset)` by updating `offset`,
    /// `element_scale` and returning the updated `index`.
    /// Return `OpIndex::Invalid()` if the resulting index is zero.
    #[inline]
    pub unsafe fn turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_2067a(
        this: *mut Self,
        mut index: OpIndex,
        offset: *mut i32,
        element_scale: *mut u8,
    ) -> OpIndex {
        while index.valid() {
            let index_op = (*(*this).matcher_).Get(V_AnyOrNone::new_OpIndex(index));
            if Self::TryAdjustOffset(this, offset, index_op, *element_scale) {
                index = OpIndex::Invalid();
                *element_scale = 0;
            } else if Self::turboshaft_TryAdjustIndex_i32_OpIndex_ptr_Operation_ref_u8_d4f57(
                this,
                *offset,
                &raw mut index,
                index_op,
                *element_scale,
            ) {
                *element_scale = 0;
                *offset = 0;
                // This function cannot optimize the index further since at this point
                // it's just a WordPtrConstant.
                return index;
            } else {
                let shift_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    ShiftOp,
                    { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
                >(index_op);
                if !shift_op.is_null() {
                    if (*shift_op).kind == shift_op_kind::kShiftLeft
                        && Self::TryAdjustElementScale(this, element_scale, ShiftOp::right(shift_op).base)
                    {
                        index = ShiftOp::left::<Word>(shift_op).base;
                        continue;
                    }
                } else {
                    let binary_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                        WordBinopOp,
                        { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
                    >(index_op);
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `Change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if (*binary_op).kind == word_binop_op_kind::kAdd
                            && Self::TryAdjustOffset(
                                this,
                                offset,
                                (*(*this).matcher_).Get(V_AnyOrNone::new_T::<Word>(WordBinopOp::right_Word(binary_op))),
                                *element_scale,
                            )
                        {
                            index = WordBinopOp::left_Word(binary_op).base;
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
    pub unsafe fn turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a10d4(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<FloatWithBits<32>> {
        let mut input = V::<FloatWithBits<32>>::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            V::<Any>::new_T::<FloatWithBits<64>>(value),
            <ValueMatch<FloatWithBits<32>>>::new(&raw mut input),
            OptionMatch::<u8>::detail_new_T_ce95b(change_op_kind::kFloatConversion),
            OptionMatch::<u8>::new(),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Float32()),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<FloatWithBits<64>>(value), &raw mut c)
            && DoubleToFloat32(c) as f64 == c
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Float32Constant_f32_e792b(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                DoubleToFloat32(c),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_UndoWord32ToWord64Conversion_V_Word_a219d(
        this: *mut Self,
        value: V<Word>,
    ) -> V<WordWithBits<32>> {
        let op = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ChangeOp, { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>(V_AnyOrNone::new_T::<Word>(value));
        if !op.is_null() {
            return V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<
                UntaggedUnion<Word, Float>,
            >(op));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_u32_1876b(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstantOp::word32((*(*this).matcher_).Cast::<ConstantOp>(V_AnyOrNone::new_T::<Word>(value))),
        )
    }

    /// Reduce the given value under the assumption that only the bits set in
    /// `truncation_mask` will be observed.
    #[inline]
    pub unsafe fn turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_76693(
        this: *mut Self,
        value: V<Word>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<Word>::new();
        let mut mask = V::<Word>::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::MatchBitwiseAnd_Word(
            (*this).matcher_,
            V::<Any>::new_T::<Word>(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_76693(
                    this,
                    input,
                    truncation_mask,
                    rep,
                );
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<Word>::new();
        let mut right_shift_kind: ShiftOp_Kind = 0;
        let mut left_shift_input = V::<Word>::new();
        if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
            V::<Any>::new_T::<Word>(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::IsRightShift(right_shift_kind)
            && (*(*this).matcher_).MatchConstantShift_Word(
                V::<Any>::new_T::<Word>(left_shift),
                &raw mut left_shift_input,
                shift_op_kind::kShiftLeft,
                value_rep,
                &raw mut left_shift_amount,
            )
            && (value_rep.MaxUnsignedValue().wrapping_shr(right_shift_amount as u32) & truncation_mask)
                == truncation_mask
        {
            if left_shift_amount == right_shift_amount {
                return left_shift_input;
            } else if left_shift_amount < right_shift_amount {
                let shift_amount =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        right_shift_amount.wrapping_sub(left_shift_amount),
                    );
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_37d3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left_shift_input, ConstOrV_Word32_u32::new_Word32(shift_amount), right_shift_kind, value_rep);
            } else if left_shift_amount > right_shift_amount {
                let shift_amount =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Constant_i32_35abd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        left_shift_amount.wrapping_sub(right_shift_amount),
                    );
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_37d3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left_shift_input, ConstOrV_Word32_u32::new_Word32(shift_amount), shift_op_kind::kShiftLeft, value_rep);
            }
        }
        value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_0e5da(
        this: *mut Self,
        left: V<Word>,
        right: isize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), left, rep);
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / MinSignedValue  =>  left == MinSignedValue
        if right == rep.MinSignedValue() {
            let equal_op = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_4d609(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(left), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, right as usize, rep)), rep.base);
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base) {
                return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_dac0f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(equal_op)));
            } else {
                return V::<Word>::new_T::<WordWithBits<32>>(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep), Self::turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_0e5da(this, left, Abs_isize(right) as isize, rep), rep);
        }
        let mut quotient = left;
        if IsPowerOfTwo_isize(right) {
            let shift = WhichPowerOfTwo_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_d8351(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
            }
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)), rep);
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, left, rep);
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_d8351(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(shift), rep);
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul =
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_2ea3> { this_: this, left };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_2ea3>::turboshaft_call_i32_i32_WordRepresentation_const_3122_2a338(&raw const LowerToMul, right as i32, WordRepresentation::Word32())
        } else {
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_2ea3>::turboshaft_call_isize_isize_WordRepresentation_const_3122_d2fd2(&raw const LowerToMul, right, WordRepresentation::Word64())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceUnsignedDiv_V_Word_usize_WordRepresentation_6eb2e(
        this: *mut Self,
        mut left: V<Word>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if IsPowerOfTwo_usize(right) {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right) as u32), rep);
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = CountTrailingZeros_usize_64(right);
        left = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(shift), rep);
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_2ea3> {
            this_: this,
            left,
            shift,
        };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_2ea3>::turboshaft_call_u32_u32_WordRepresentation_const_3167_059f1(&raw const LowerToMul, right as u32, WordRepresentation::Word32())
        } else {
            MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_2ea3>::turboshaft_call_usize_usize_WordRepresentation_const_3167_38f91(&raw const LowerToMul, right, WordRepresentation::Word64())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_1baa2(
        this: *mut Self,
        mut condition: V<WordWithBits<32>>,
        negated: *mut bool,
    ) -> optional_V_Word32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchEqual_Word32(
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<WordWithBits<32>>(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if OperationMatcher::MatchWordSub_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::Word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0a6c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left), ConstOrV_Word32_u32::new_Word32(right));
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchEqual_Word32(
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                let mut mask = V::<WordWithBits<32>>::new();
                let mut k1: u32 = 0;
                let mut k2: u32 = 0;
                if OperationMatcher::MatchBitwiseAnd_Word32(
                    (*this).matcher_,
                    V::<Any>::new_T::<WordWithBits<32>>(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::Word32(),
                ) && (*(*this).matcher_)
                    .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(mask), &raw mut k1)
                    && (*(*this).matcher_)
                        .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut k2)
                    && k1 == k2
                    && IsPowerOfTwo_u32(k1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V::<WordWithBits<32>>::new();
            let mut k2_index = V::<WordWithBits<32>>::new();
            let mut x = V::<WordWithBits<32>>::new();
            let mut k1_int: i32 = 0;
            let mut k1: u32 = 0;
            let mut k2: u32 = 0;
            if OperationMatcher::MatchBitwiseAnd_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut shift,
                &raw mut k2_index,
                WordRepresentation::Word32(),
            ) && (*(*this).matcher_).MatchConstantRightShift::<WordWithBits<32>>(
                V::<Any>::new_T::<WordWithBits<32>>(shift),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut k1_int,
            ) && (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(k2_index), &raw mut k2)
            {
                k1 = k1_int as u32;
                if k1 <= CountLeadingZeros_u32_32(k2) && (k2 as usize).wrapping_shl(k1) <= u32::MAX as usize {
                    return optional_V_Word32::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ad18f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(x), ConstOrV_Word32_u32::new(k2.wrapping_shl(k1))));
                }
            }
            // Select(x, true, false) => x
            let select = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<SelectOp, { OperationT::<SelectOp>::turboshaft_opcode_f3805 }>(V_AnyOrNone::new_T::<WordWithBits<32>>(condition));
            if !select.is_null() {
                let mut left_val = Self::MatchBoolConstant(this, SelectOp::vtrue(select));
                let mut right_val = Self::MatchBoolConstant(this, SelectOp::vfalse(select));
                if left_val.__Cr_to_bool_const_b2e93() && right_val.__Cr_to_bool_const_b2e93() {
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val)
                        == *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return optional_V_Word32::__Cr_new_T_389_124fd(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2364>,
                        >::turboshaft_Word32Constant_i32_35abd(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_edd0>(this))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val) as i32,
                        ));
                    }
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val) == false {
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
        if reduced {
            optional_V_Word32::__Cr_new_T_389_124fd(condition)
        } else {
            optional_V_Word32::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }
}

impl MachineOptimizationReducer<EmitProjectionReducer_c39a> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e3233(this: *mut Self) {
        EmitProjectionReducer_c39a::turboshaft_ctor_29fed(this as *mut EmitProjectionReducer_c39a);
        (*this).broker =
            PipelineData::broker(Assembler_GraphVisitor_01e4::data(Self::Asm::<Assembler_GraphVisitor_01e4>(this)));
        (*this).matcher_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        (*this).ensure_deterministic_nan =
            PipelineData::is_wasm(Assembler_GraphVisitor_01e4::data(Self::Asm::<Assembler_GraphVisitor_01e4>(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceChange_V_Untagged_Kind_Assumption_RegisterRepresentati_e7fa0(
        this: *mut Self,
        mut input: V_Untagged,
        kind: ChangeOp_Kind,
        assumption: ChangeOp_Assumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V_Untagged {
        if ShouldSkipOptimizationStep() {
            return V_Untagged::new_OpIndex(UniformReducerAdapter_8c77::ReduceChange_V_Untagged_Kind_4f83(
                this as *mut UniformReducerAdapter_8c77,
                input,
                kind,
                assumption,
                from,
                to,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(from.base, WordRepresentation::Word32().base.base) {
            input = V_Untagged::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(
                this,
                V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(
                    input,
                )),
            ));
        }
        let mut value: usize = 0;
        if from.base.IsWord()
            && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input),
                WordRepresentation::new_RegisterRepresentation(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_Kind_cbd3(kind, from, to) {
                139 => {
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_isize_62a11(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as i32 as isize,
                        ),
                    );
                }
                138 => {
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32 as usize,
                        ),
                    );
                }
                269 => return V_Untagged::new_T::<FloatWithBits<32>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_b0cf>,
                >::turboshaft_Float32Constant_Float32_ca76d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Float32::FromBits(value as u32),
                )),
                413 => return V_Untagged::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_b0cf>,
                >::turboshaft_Float64Constant_Float64_fba03(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Float64::FromBits(value),
                )),
                390 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as i32 as f64,
                        ),
                    );
                }
                406 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as isize as f64,
                        ),
                    );
                }
                391 => {
                    return V_Untagged::new_T::<FloatWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32 as f64,
                        ),
                    );
                }
                28 => {
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            value as u32,
                        ),
                    );
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_)
                .MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Float32::get_scalar(&raw const value) as f64,
                    ),
                );
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value.get_bits(),
                    ),
                );
            }
        }
        let mut value = Float64::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float64().base)
            && (*(*this).matcher_)
                .MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float32().base)
            {
                return V_Untagged::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        DoubleToFloat32_NoInline(Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_usize_654fc(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        base_bit_cast_T_144_2b5b3::<Float64, usize>(&raw const value),
                    ),
                );
            }
            if kind == change_op_kind::kSignedFloatTruncateOverflowToMin {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= kMaxDoubleRepresentableInt64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V_Untagged::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_isize_62a11(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        ),
                    );
                }
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            result,
                        ),
                    );
                }
            }
            if kind == change_op_kind::kJSFloatTruncate
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        DoubleToInt32_NoInline(Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if kind == change_op_kind::kExtractHighHalf {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        (value.get_bits() >> 32) as u32,
                    ),
                );
            }
            if kind == change_op_kind::kExtractLowHalf {
                return V_Untagged::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value.get_bits() as u32,
                    ),
                );
            }
        }
        let mut value = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_)
                .MatchFloat32Constant(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        value as f64,
                    ),
                );
            }
        }
        let input_op = (*(*this).matcher_).Get(V_AnyOrNone::new_T::<UntaggedUnion<Word, Float>>(input));
        let change_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            ChangeOp,
            { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a },
        >(input_op);
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, to.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, from.base)
                && ChangeOp::IsReversibleBy(change_op, kind, signalling_nan_possible)
            {
                return ChangeOp::input::<UntaggedUnion<Word, Float>>(change_op);
            }
        }
        V_Untagged::new_OpIndex(UniformReducerAdapter_8c77::ReduceChange_V_Untagged_Kind_4f83(
            this as *mut UniformReducerAdapter_8c77,
            input,
            kind,
            assumption,
            from,
            to,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_6008b(
        this: *mut Self,
        hi_word32: V<WordWithBits<32>>,
        lo_word32: V<WordWithBits<32>>,
    ) -> V<FloatWithBits<64>> {
        if ShouldSkipOptimizationStep() {
            return V::<FloatWithBits<64>>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_V_Word32_V_Word32_147_5f2e0(this as *mut UniformReducerAdapter_8c77, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher_)
            .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(hi_word32), &raw mut hi)
            && (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                base_bit_cast_T_144_2b5b3::<usize, f64>(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V::<FloatWithBits<64>>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32_V_Word32_V_Word32_147_5f2e0(this as *mut UniformReducerAdapter_8c77, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTaggedBitcast_V_Any_RegisterRepresentation_RegisterRepresenta_a9dde(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> V<Any> {
        if ShouldSkipOptimizationStep() {
            return V::<Any>::new_OpIndex(UniformReducerAdapter_8c77::ReduceTaggedBitcast_V_Any_9e5d(
                this as *mut UniformReducerAdapter_8c77,
                input,
                from,
                to,
                kind,
            ));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(V_AnyOrNone::new_T::<Any>(input));
        if !input_bitcast.is_null() {
            if op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::WordPtr(),
            ) && op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::Tagged(),
            ) {
                return V::<Any>::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(V_AnyOrNone::new_T::<Any>(input));
        if !input_bitcast.is_null()
            && to.base.IsWord()
            && (kind == tagged_bitcast_op_kind::kSmi || (*input_bitcast).kind == tagged_bitcast_op_kind::kSmi)
        {
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, to.base) {
                return V::<Any>::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, RegisterRepresentation::Word32().base) {
                return V::<Any>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_410c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(TaggedBitcastOp::input(input_bitcast))));
            }
            return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_25b56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(TaggedBitcastOp::input(input_bitcast))));
        }
        // Try to constant-fold TaggedBitcast from Word Constant to Word.
        if to.base.IsWord() {
            let cst = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                V_AnyOrNone::new_T::<Any>(input),
            );
            if !cst.is_null() {
                if (*cst).kind == constant_op_kind::kWord32 || (*cst).kind == constant_op_kind::kWord64 {
                    if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                        return V::<Any>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
            V_AnyOrNone::new_T::<Any>(input),
        );
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::IsIntegral(cst)
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Tagged().base)
            {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if (ConstantOp::integral(cst) as u32 as isize & kSmiTagMask) == kSmiTag as isize {
                    return V::<Any>::new_T::<Smi>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_SmiConstant_Tagged_Smi_7a702(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            Tagged_Smi::new_usize(ConstantOp::integral(cst)),
                        ),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if (*cst).kind == constant_op_kind::kSmi {
                if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word32().base) {
                    return V::<Any>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::smi(cst).base.ptr() as u32,
                        ),
                    );
                } else if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                    return V::<Any>::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstantOp::smi(cst).base.ptr(),
                        ),
                    );
                }
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_8c77::ReduceTaggedBitcast_V_Any_9e5d(
            this as *mut UniformReducerAdapter_8c77,
            input,
            from,
            to,
            kind,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_3a772(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if ShouldSkipOptimizationStep() {
            return V::<Float>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_ecc7b(this as *mut UniformReducerAdapter_8c77, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(input), &raw mut f32_k)
        {
            let mut result = 0.0f32;
            match kind {
                float_unary_op_kind::kAbs => {
                    result = abs(f32_k);
                }
                float_unary_op_kind::kNegate => {
                    result = -f32_k;
                }
                float_unary_op_kind::kSilenceNaN => {
                    result = f32_k;
                }
                float_unary_op_kind::kRoundDown => {
                    result = floor(f32_k);
                }
                float_unary_op_kind::kRoundUp => {
                    result = __math_ceil_f32_c1fa4(f32_k);
                }
                float_unary_op_kind::kRoundToZero => {
                    result = trunc(f32_k);
                }
                float_unary_op_kind::kRoundTiesEven => {
                    result = nearbyint(f32_k);
                }
                float_unary_op_kind::kLog => {
                    result = log(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSqrt => {
                    result = sqrt(f32_k);
                }
                float_unary_op_kind::kExp => {
                    result = exp(f32_k as f64) as f32;
                }
                float_unary_op_kind::kExpm1 => {
                    result = expm1(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSin => {
                    result = sin(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCos => {
                    result = cos(f32_k as f64) as f32;
                }
                float_unary_op_kind::kSinh => {
                    result = sinh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCosh => {
                    result = cosh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAcos => {
                    result = acos(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAsin => {
                    result = asin(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAsinh => {
                    result = asinh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAcosh => {
                    result = acosh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kTan => {
                    result = tan(f32_k as f64) as f32;
                }
                float_unary_op_kind::kTanh => {
                    result = tanh(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog2 => {
                    result = log2(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog10 => {
                    result = log10(f32_k as f64) as f32;
                }
                float_unary_op_kind::kLog1p => {
                    result = log1p(f32_k as f64) as f32;
                }
                float_unary_op_kind::kCbrt => {
                    result = cbrt(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAtan => {
                    result = atan(f32_k as f64) as f32;
                }
                float_unary_op_kind::kAtanh => {
                    result = atanh(f32_k as f64) as f32;
                }
                _ => {}
            }
            if !isnan(result) {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
                && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(input), &raw mut f64_k)
            {
                let mut result = 0.0f64;
                match kind {
                    float_unary_op_kind::kAbs => {
                        result = abs_f64(f64_k);
                    }
                    float_unary_op_kind::kNegate => {
                        result = -f64_k;
                    }
                    float_unary_op_kind::kSilenceNaN => {
                        result = f64_k;
                    }
                    float_unary_op_kind::kRoundDown => {
                        result = rt::math::floor(f64_k);
                    }
                    float_unary_op_kind::kRoundUp => {
                        result = rt::math::ceil(f64_k);
                    }
                    float_unary_op_kind::kRoundToZero => {
                        result = rt::math::trunc(f64_k);
                    }
                    float_unary_op_kind::kRoundTiesEven => {
                        result = rt::math::nearbyint(f64_k);
                    }
                    float_unary_op_kind::kLog => {
                        result = log(f64_k);
                    }
                    float_unary_op_kind::kSqrt => {
                        result = rt::math::sqrt(f64_k);
                    }
                    float_unary_op_kind::kExp => {
                        result = exp(f64_k);
                    }
                    float_unary_op_kind::kExpm1 => {
                        result = expm1(f64_k);
                    }
                    float_unary_op_kind::kSin => {
                        result = sin(f64_k);
                    }
                    float_unary_op_kind::kCos => {
                        result = cos(f64_k);
                    }
                    float_unary_op_kind::kSinh => {
                        result = sinh(f64_k);
                    }
                    float_unary_op_kind::kCosh => {
                        result = cosh(f64_k);
                    }
                    float_unary_op_kind::kAcos => {
                        result = acos(f64_k);
                    }
                    float_unary_op_kind::kAsin => {
                        result = asin(f64_k);
                    }
                    float_unary_op_kind::kAsinh => {
                        result = asinh(f64_k);
                    }
                    float_unary_op_kind::kAcosh => {
                        result = acosh(f64_k);
                    }
                    float_unary_op_kind::kTan => {
                        result = tan(f64_k);
                    }
                    float_unary_op_kind::kTanh => {
                        result = tanh(f64_k);
                    }
                    float_unary_op_kind::kLog2 => {
                        result = log2(f64_k);
                    }
                    float_unary_op_kind::kLog10 => {
                        result = log10(f64_k);
                    }
                    float_unary_op_kind::kLog1p => {
                        result = log1p(f64_k);
                    }
                    float_unary_op_kind::kCbrt => {
                        result = cbrt(f64_k);
                    }
                    float_unary_op_kind::kAtan => {
                        result = atan(f64_k);
                    }
                    float_unary_op_kind::kAtanh => {
                        result = atanh(f64_k);
                    }
                    _ => {}
                }
                if !isnan_f64(result) {
                    return V::<Float>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter_b0cf>,
                    >::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V::<Float>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter_b0cf>,
                    >::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f64::NAN,
                    ));
                }
            }
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_ecc7b(this as *mut UniformReducerAdapter_8c77, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_f22c9(
        this: *mut Self,
        mut input: V<Word>,
        kind: WordUnaryOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_V_Word_Kind_WordRepresentation_147_ec5d7(this as *mut UniformReducerAdapter_8c77, input, kind, rep));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            input = Self::TryRemoveWord32ToWord64Conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<Word>(input), &raw mut w32_k)
        {
            match kind {
                word_unary_op_kind::kReverseBytes => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ReverseBytes_u32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kCountLeadingZeros => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountLeadingZeros_u32_32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kCountTrailingZeros => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountTrailingZeros_u32_32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kPopCount => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountPopulation_u32(w32_k),
                        ),
                    );
                }
                word_unary_op_kind::kSignExtend8 => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w32_k as i8 as i32,
                        ),
                    );
                }
                word_unary_op_kind::kSignExtend16 => {
                    return V::<Word>::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w32_k as i16 as i32,
                        ),
                    );
                }
                _ => {}
            }
        } else {
            let mut w64_k: usize = 0;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base)
                && (*(*this).matcher_)
                    .MatchIntegralWord64Constant_usize_ptr(V::<Any>::new_T::<Word>(input), &raw mut w64_k)
            {
                match kind {
                    word_unary_op_kind::kReverseBytes => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ReverseBytes_usize(w64_k),
                        ));
                    }
                    word_unary_op_kind::kCountLeadingZeros => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountLeadingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kCountTrailingZeros => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountTrailingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kPopCount => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_usize_654fc(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            CountPopulation_usize(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend8 => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_isize_62a11(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w64_k as i8 as isize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend16 => {
                        return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word64Constant_isize_62a11(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            w64_k as i16 as isize,
                        ));
                    }
                    _ => {}
                }
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::turboshaft_ReduceWordUnary_V_Word_Kind_WordRepresentation_V_Word_Kind_WordRepresentation_147_ec5d7(this as *mut UniformReducerAdapter_8c77, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatBinop_V_Float_V_Float_Kind_FloatRepresentation_32d5e(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if ShouldSkipOptimizationStep() {
            return V::<Float>::new_OpIndex(UniformReducerAdapter_8c77::ReduceFloatBinop_V_Float_V_Float_f6eb(
                this as *mut UniformReducerAdapter_8c77,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(lhs))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::turboshaft_ReduceFloatBinop_V_Float_V_Float_Kind_FloatRepresentation_32d5e(
                this, rhs, lhs, kind, rep,
            );
        }
        // constant folding
        let mut k1 = 0.0f32;
        let mut k2 = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k2)
        {
            let mut result = 0.0f32;
            match kind {
                float_binop_op_kind::kAdd => {
                    result = k1 + k2;
                }
                float_binop_op_kind::kMul => {
                    result = k1 * k2;
                }
                float_binop_op_kind::kSub => {
                    result = k1 - k2;
                }
                float_binop_op_kind::kMin => {
                    result = JSMin_f32(k1, k2);
                }
                float_binop_op_kind::kMax => {
                    result = JSMax_f32(k1, k2);
                }
                float_binop_op_kind::kDiv => {
                    result = k1 / k2;
                }
                float_binop_op_kind::kPower => {
                    result = pow(k1 as f64, k2 as f64) as f32;
                }
                float_binop_op_kind::kAtan2 => {
                    result = atan2(k1 as f64, k2 as f64) as f32;
                }
                float_binop_op_kind::kMod => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            if !isnan(result) {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
        }
        let mut k1 = 0.0f64;
        let mut k2 = 0.0f64;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
            && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k2)
        {
            let mut result = 0.0f64;
            match kind {
                float_binop_op_kind::kAdd => {
                    result = k1 + k2;
                }
                float_binop_op_kind::kMul => {
                    result = k1 * k2;
                }
                float_binop_op_kind::kSub => {
                    result = k1 - k2;
                }
                float_binop_op_kind::kMin => {
                    result = JSMin_f64(k1, k2);
                }
                float_binop_op_kind::kMax => {
                    result = JSMax_f64(k1, k2);
                }
                float_binop_op_kind::kDiv => {
                    result = k1 / k2;
                }
                float_binop_op_kind::kMod => {
                    result = Modulo(k1, k2);
                }
                float_binop_op_kind::kPower => {
                    result = pow(k1, k2);
                }
                float_binop_op_kind::kAtan2 => {
                    result = atan2(k1, k2);
                }
                _ => {}
            }
            if !isnan_f64(result) {
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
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
            // NaN <op> rhs  =>  NaN (except for Kind::kPower).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<Float>(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V::<Any>::new_T::<Float>(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::<Float>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<Float>(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V::<Any>::new_T::<Float>(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::<Float>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float64Constant_f64_05640(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Float>(rhs))
        {
            if kind == float_binop_op_kind::kMul {
                // lhs * 1  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 2.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatAdd_V_Float_V_Float_FloatRepresentation_a4335(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f0dbe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, rep);
                }
            }
            if kind == float_binop_op_kind::kDiv {
                // lhs / 1  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f0dbe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && IsPowerOfTwo_usize(Double::new(k as f64).Significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_c9ae5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, recip as f64, rep)), rep);
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<Float>(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && IsPowerOfTwo_usize(Double::new(k).Significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_c9ae5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, recip, rep)), rep);
                        }
                    }
                }
            }
            if kind == float_binop_op_kind::kMod {
                // x % 0  =>  NaN
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0) {
                    return V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, f64::NAN, rep));
                }
            }
            if kind == float_binop_op_kind::kSub {
                // lhs - +0.0  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kAdd {
                // lhs + -0.0  =>  lhs
                if !signalling_nan_possible && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kPower {
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.0)
                    || (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 1.0, rep));
                }
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatMul_V_Float_V_Float_FloatRepresentation_c9ae5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, lhs, rep);
                }
                if (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let mut result = VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::NewLoopInvariantVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base, rep.base.base);
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b0cf>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_628f9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_a1540(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConditionWithHint::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatLessThanOrEqual_OpIndex_OpIndex_RegisterRepresentation_b3fcb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, -f64::INFINITY, rep), rep.base), branch_hint::kFalse), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_SetVariable_Variable_OpIndex_5ddc5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, f64::INFINITY, rep));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_80522(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer_c39a>>::turboshaft_SetVariable_Variable_OpIndex_5ddc5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatSqrt_V_Float_FloatRepresentation_12e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatAdd_V_Float_V_Float_FloatRepresentation_a4335(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, lhs, V::<Float>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatConstant_f64_FloatRepresentation_b5fd9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0.0, rep)), rep), rep).base);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_573ff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::<Float>::new_OpIndex(VariableReducer::<
                        MachineOptimizationReducer<EmitProjectionReducer_c39a>,
                    >::GetVariable(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base,
                        result,
                    ));
                }
            }
        }
        if !signalling_nan_possible
            && kind == float_binop_op_kind::kSub
            && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::IsSupported(float_unary_op_kind::kRoundUp, rep)
                && (*(*this).matcher_).MatchFloatRoundDown(V::<Any>::new_T::<Float>(rhs), &raw mut a, rep)
                && (*(*this).matcher_).MatchFloatSub(V::<Any>::new_T::<Float>(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher_).MatchFloat(V::<Any>::new_T::<Float>(b), -0.0)
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatRoundUp_V_Float_FloatRepresentation_88bed(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_FloatNegate_V_Float_FloatRepresentation_f0dbe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, rhs, rep);
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_8c77::ReduceFloatBinop_V_Float_V_Float_f6eb(
            this as *mut UniformReducerAdapter_8c77,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_50853(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordBinop_V_Word_V_Word_c957(
                this as *mut UniformReducerAdapter_8c77,
                left,
                right,
                kind,
                rep,
            ));
        }
        let is_64 = op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base);
        if !is_64 {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
        {
            return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_50853(
                this, right, left, kind, rep,
            );
        }
        // constant folding
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(left),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(right),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                word_binop_op_kind::kAdd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1.wrapping_add(k2), rep),
                word_binop_op_kind::kMul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1.wrapping_mul(k2), rep),
                word_binop_op_kind::kBitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1 & k2, rep),
                word_binop_op_kind::kBitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1 | k2, rep),
                word_binop_op_kind::kBitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1 ^ k2, rep),
                word_binop_op_kind::kSub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k1.wrapping_sub(k2), rep),
                word_binop_op_kind::kSignedMulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { SignedMulHigh64(k1 as isize, k2 as isize) } else { SignedMulHigh32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedMulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { UnsignedMulHigh64(k1, k2) } else { UnsignedMulHigh32(k1 as u32, k2 as u32) as usize }, rep),
                word_binop_op_kind::kSignedDiv => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { SignedDiv64(k1 as isize, k2 as isize) } else { SignedDiv32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedDiv => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { UnsignedDiv64(k1, k2) } else { UnsignedDiv32(k1 as u32, k2 as u32) as usize }, rep),
                word_binop_op_kind::kSignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { SignedMod64(k1 as isize, k2 as isize) } else { SignedMod32(k1 as i32, k2 as i32) as isize } as usize, rep),
                word_binop_op_kind::kUnsignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, if is_64 { UnsignedMod64(k1, k2) } else { UnsignedMod32(k1 as u32, k2 as u32) as usize }, rep),
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kBitwiseAnd
            && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
        {
            let mut right_bitfield = BitfieldCheck::Detect(
                (*this).matcher_,
                Assembler_GraphVisitor_01e4::output_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)),
                right,
            );
            if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::Detect((*this).matcher_, Assembler_GraphVisitor_01e4::output_graph(Self::Asm::<Assembler_GraphVisitor_01e4>(this)), left);
                if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::TryCombine(__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut left_bitfield), *__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_deref_6b635(&raw mut right_bitfield));
                    if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_to_bool_const_f2ef7(&raw const combined_bitfield) {
                        let mut source = (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).source;
                        if (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).truncate_from_64_bit {
                            source = V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_25b56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast_T::<Word>(source))));
                        }
                        return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8bb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b1c91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(source)), ConstOrV_Word32_u32::new((*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).mask))), ConstOrV_Word32_u32::new((*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_a8b03>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).masked_value)));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {MatchIntegralWordConstant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut k1 = V::<Word>::new();
            if WordBinopOp::IsAssociative(kind)
                && OperationMatcher::MatchWordBinop_Word(
                    (*this).matcher_,
                    V::<Any>::new_T::<Word>(left),
                    ValueMatch_Word_0::new(&raw mut a),
                    ValueMatch_Word_0::new(&raw mut k1),
                    OptionMatch::<u8>::detail_new_T_ce95b(kind),
                    OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
                )
                && (*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(k1))
            {
                let mut k2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Word>(left))).saturated_use_count.Is(0) {
                    return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_50853(
                        this,
                        a,
                        Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_50853(
                            this, k1, k2, kind, rep,
                        ),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                word_binop_op_kind::kSub => {
                    // left - k  =>  left + -k
                    return Self::turboshaft_ReduceWordBinop_V_Word_V_Word_Kind_WordRepresentation_50853(this, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, right_value.wrapping_neg(), rep), word_binop_op_kind::kAdd, rep);
                }
                word_binop_op_kind::kAdd => {
                    // left + 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                }
                word_binop_op_kind::kBitwiseXor => {
                    // left ^ 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                    // left ^ 1  =>  left == 0  if left is 0 or 1
                    if right_value == 1 && Self::IsBit(this, left) {
                        return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8bb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(left)), ConstOrV_Word32_u32::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::MatchBitwiseXor_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher_).MatchIntegralWordConstant(V::<Any>::new_T::<Word>(y), rep, &raw mut k)
                        && k == -1
                    {
                        return x;
                    }
                }
                word_binop_op_kind::kBitwiseOr => {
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
                    let mut k1: usize = 0;
                    let mut k2 = right_value;
                    if OperationMatcher::MatchBitwiseAnd_Word(
                        (*this).matcher_,
                        V::<Any>::new_T::<Word>(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                        V::<Any>::new_T::<Word>(y),
                        rep,
                        &raw mut k1,
                        std::ptr::null_mut::<isize>(),
                    ) && (k1 | k2) == rep.MaxUnsignedValue()
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseOr_V_Word_V_Word_WordRepresentation_ff6f9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, right, rep);
                    }
                }
                word_binop_op_kind::kMul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_6849f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right_value) as u32), rep);
                    }
                }
                word_binop_op_kind::kBitwiseAnd => {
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
                        let left_ignore_extensions: V<Word> = if Self::IsWord32ConvertedToWord64(
                            this,
                            V::<Any>::new_T::<Word>(left),
                            std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
                        ) {
                            V::<Word>::new_T::<WordWithBits<32>>(
                                Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, left),
                            )
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::Word32(),
                        ) && a.base.op_eq(b.base)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if Self::IsBit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::TryMatchHeapObject(this, V::<Any>::new_T::<Word>(left), 0) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 1, rep);
                        } else if Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_dc9b0 },
                            { OpMaskT_ConstantOp_d798::turboshaft_value_a739c },
                        >(Assembler_GraphVisitor_01e4::Get(
                            Self::Asm::<Assembler_GraphVisitor_01e4>(this),
                            left.base,
                        )) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                        }
                    }
                    // asm.js often benefits from these transformations, to optimize out
                    // unnecessary memory access alignment masks. Conventions used in
                    // the comments below:
                    // x, y: arbitrary values
                    // K, L, M: arbitrary constants
                    // (-1 << K) == mask: the right-hand side of the bitwise AND.
                    if Self::IsNegativePowerOfTwo(right_value_signed) {
                        let mask = right_value;
                        let K = CountTrailingZeros64(mask) as i32;
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut L: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher_).MatchConstantLeftShift_Word(
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            rep,
                            &raw mut L,
                        ) && L >= K
                        {
                            return left;
                        }
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut L: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, right, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, L, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V::<Any>::new_T::<Word>(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(x2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V::<Any>::new_T::<Word>(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut K2: i32 = 0;
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V::<Any>::new_T::<Word>(x),
                                &raw mut x1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V::<Any>::new_T::<Word>(y),
                                &raw mut y1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, right, rep), y, rep);
                            }
                        } else if OperationMatcher::MatchWordMul_Word(
                            (*this).matcher_,
                            V::<Any>::new_T::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut L: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V::<Any>::new_T::<Word>(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return left;
                            }
                        }
                    }
                }
                word_binop_op_kind::kSignedDiv => {
                    return Self::turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_9aa4e(
                        this,
                        left,
                        right_value_signed,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedDiv => {
                    return Self::turboshaft_ReduceUnsignedDiv_V_Word_usize_WordRepresentation_cbe78(
                        this,
                        left,
                        right_value,
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if op_eq_isize_i32_i32_i32(
                        right_value_signed,
                        turboshaft_any_of_da08d::<i32, __tuple_impl_b6ae>::new(&0, &1, &-1),
                    ) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                    }
                    if right_value_signed != rep.MinSignedValue() {
                        right_value_signed = Abs_isize(right_value_signed) as isize;
                    }
                    // left % 2^n  =>  ((left + m) & (2^n - 1)) - m
                    // where m = (left >> bits-1) >>> bits-n
                    // This is a branch-free version of the following:
                    // left >= 0 ? left & (2^n - 1)
                    //           : ((left + (2^n - 1)) & (2^n - 1)) - (2^n - 1)
                    // Adding and subtracting (2^n - 1) before and after the bitwise-and
                    // keeps the result congruent modulo 2^n, but shifts the resulting
                    // value range to become -(2^n - 1) ... 0.
                    if IsPowerOfTwo_isize(right_value_signed) {
                        let bits = rep.base.base.bit_width() as u32;
                        let n = WhichPowerOfTwo_isize(right_value_signed) as u32;
                        let m = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_5ea0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(bits.wrapping_sub(1)), rep), ConstOrV_Word32_u32::new(bits.wrapping_sub(n)), rep);
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, m, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `IntDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordMul_V_Word_V_Word_WordRepresentation_b52c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntDiv_V_Word_V_Word_WordRepresentation_11995(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, right, rep), right, rep), rep);
                }
                word_binop_op_kind::kUnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `UintDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordMul_V_Word_V_Word_WordRepresentation_b52c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, right, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_UintDiv_V_Word_V_Word_WordRepresentation_9f356(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, right, rep), rep), rep);
                }
                word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kAdd {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(zero))
            {
                y = right;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, y, x, rep);
            }
            // x + (0 - y) => x - y
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(zero))
            {
                x = left;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(left))
            && op_eq_any_of_Kind_Kind_Kind_Kind(
                kind,
                <turboshaft_any_of_0a92f<u8>>::new(
                    &word_binop_op_kind::kSignedDiv,
                    &word_binop_op_kind::kUnsignedDiv,
                    &word_binop_op_kind::kUnsignedMod,
                    &word_binop_op_kind::kSignedMod,
                ),
            )
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
        }
        if left.base.op_eq(right.base) {
            let mut x = left;
            match kind {
                // x & x  =>  x
                // x | x  =>  x
                word_binop_op_kind::kBitwiseAnd | word_binop_op_kind::kBitwiseOr => return x,
                // x ^ x  =>  0
                // x - x  =>  0
                // x % x  =>  0
                word_binop_op_kind::kBitwiseXor | word_binop_op_kind::kSub | word_binop_op_kind::kSignedMod | word_binop_op_kind::kUnsignedMod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep),
                // x / x  =>  x != 0
                word_binop_op_kind::kSignedDiv | word_binop_op_kind::kUnsignedDiv => {
                    let mut zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8bb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_d0e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(left), V::<Any>::new_T::<Word>(zero), rep.base)), ConstOrV_Word32_u32::new(0));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ZeroExtendWord32ToRep_V_Word32_WordRepresentation_7a891(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, result, rep);
                }
                word_binop_op_kind::kAdd | word_binop_op_kind::kMul | word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        let mut ror =
            Self::turboshaft_TryReduceToRor_V_Word_V_Word_Kind_WordRepresentation_967d9(this, left, right, kind, rep);
        if ror.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<V<Word>>::__Cr_op_deref_67575(&raw mut ror);
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordBinop_V_Word_V_Word_c957(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TryReduceRorInTree_V_Word_V_Word_Kind_WordRepresentation_a5b30(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> __Cr_optional_15d95<V<Word>> {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        let kMaxOperands: usize = 8;
        rt::local!(operands, base_SmallVector_fb147<OpIndex, 8>);
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(operands);
        let _operands = rt::guard(operands);
        rt::local!(worklist, base_SmallVector_fb147<OpIndex, 8>);
        <base_SmallVector_fb147<OpIndex, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(worklist);
        let _worklist = rt::guard(worklist);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(worklist, left.base);
        <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(worklist, right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !<base_SmallVector_fb147<OpIndex, 8>>::empty(worklist)
            && <base_SmallVector_fb147<OpIndex, 8>>::size(operands) < kMaxOperands
        {
            let current_op = *<base_SmallVector_fb147<OpIndex, 8>>::back(worklist);
            <base_SmallVector_fb147<OpIndex, 8>>::base_pop_back_usize_7af63(worklist, 1);
            let binop = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<WordBinopOp, { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(V_AnyOrNone::new_OpIndex(current_op));
            if !binop.is_null() && (*binop).kind == kind {
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
                    worklist,
                    WordBinopOp::right_Word(binop).base,
                );
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(
                    worklist,
                    WordBinopOp::left_Word(binop).base,
                );
            } else {
                <base_SmallVector_fb147<OpIndex, 8>>::base_push_back_T_935c9(operands, current_op);
                let shift = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(current_op));
                if !shift.is_null() {
                    if (*shift).kind == shift_op_kind::kShiftLeft {
                        has_shl = true;
                    }
                    if (*shift).kind == shift_op_kind::kShiftRightLogical {
                        has_shr = true;
                    }
                }
            }
        }
        if !has_shl || !has_shr {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        if <base_SmallVector_fb147<OpIndex, 8>>::size(operands) <= 2 {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
            'next: {
                let op1 = *<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, i);
                let s1 = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
                    'next2: {
                        let op2 = *<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, j);
                        let s2 = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_OpIndex(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let shl_node: *const ShiftOp;
                        let shr_node: *const ShiftOp;
                        if (*s1).kind == shift_op_kind::kShiftLeft && (*s2).kind == shift_op_kind::kShiftRightLogical {
                            shl_node = s1;
                            shr_node = s2;
                        } else if (*s1).kind == shift_op_kind::kShiftRightLogical
                            && (*s2).kind == shift_op_kind::kShiftLeft
                        {
                            shl_node = s2;
                            shr_node = s1;
                        } else {
                            break 'next2;
                        }
                        if ShiftOp::left::<Word>(shl_node).base.op_ne(ShiftOp::left::<Word>(shr_node).base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_6463a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ShiftOp::left::<Word>(shl_node), ConstOrV_Word32_u32::new_Word32(ShiftOp::right(shr_node)), rep);
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < <base_SmallVector_fb147<OpIndex, 8>>::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_93a28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, result, V::<Word>::new_OpIndex(*<base_SmallVector_fb147<OpIndex, 8>>::op_index(operands, k)), kind, rep);
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !<base_SmallVector_fb147<OpIndex, 8>>::empty(worklist) {
                                    result = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_93a28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, result, V::<Word>::new_OpIndex(*<base_SmallVector_fb147<OpIndex, 8>>::back(worklist)), kind, rep);
                                    <base_SmallVector_fb147<OpIndex, 8>>::base_pop_back_usize_7af63(worklist, 1);
                                }
                                return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(result);
                            }
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn turboshaft_TryReduceToRor_V_Word_V_Word_Kind_WordRepresentation_967d9(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> __Cr_optional_15d95<V<Word>> {
        // Recognize rotation, we are matcher_.Matching and transforming as follows
        // (assuming kWord32, kWord64 is handled correspondingly):
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if 1 <= y < 32
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if 1 <= y < 32
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // an effective rotation amount of 0.

        if !op_eq(
            kind,
            <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                &word_binop_op_kind::kBitwiseOr,
                &word_binop_op_kind::kBitwiseXor,
            ),
        ) {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::turboshaft_TryReduceRorInTree_V_Word_V_Word_Kind_WordRepresentation_a5b30(
            this, left, right, kind, rep,
        );
        if ror.__Cr_to_bool_const_b2e93() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Word>(left));
        if high.is_null() {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut low = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Word>(right));
        if low.is_null() {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        if (*low).kind == shift_op_kind::kShiftLeft {
            __Cr_swap_T_T_41_4e003::<*const ShiftOp>(&raw mut low, &raw mut high);
        }
        if (*high).kind != shift_op_kind::kShiftLeft || (*low).kind != shift_op_kind::kShiftRightLogical {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let x = ShiftOp::left::<Word>(high);
        if ShiftOp::left::<Word>(low).base.op_ne(x.base) {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(high)),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(low)),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) && k1.wrapping_add(k2) == rep.base.base.bit_width() as usize
            && k1 >= 0
            && k2 >= 0
        {
            if k1 == 0 || k2 == 0 {
                if kind == word_binop_op_kind::kBitwiseXor {
                    return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep));
                } else {
                    return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(x);
                }
            }
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_6463a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)), rep));
        }
        if kind == word_binop_op_kind::kBitwiseXor {
            // Can't guarantee that rotation amount is not 0.
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043();
        }
        let mut a = V::<Word>::new();
        let mut b = V::<Word>::new();
        let mut k: usize = 0;
        if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_6463a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<Word>(b)), rep));
        } else if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return __Cr_optional_15d95::<V<Word>>::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_RotateRight_V_Word_ConstOrV_Word32_u32_WordRepresentation_6463a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)), rep));
        }
        __Cr_optional_15d95::<V<Word>>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOverflowCheckedBinop_V_Word_V_Word_Kind_WordRepresentation_8477b(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V<Tuple_Word_Word32> {
        if ShouldSkipOptimizationStep() {
            return V::<Tuple_Word_Word32>::new_OpIndex(
                UniformReducerAdapter_8c77::ReduceOverflowCheckedBinop_V_Word_V_Word_efc3(
                    this as *mut UniformReducerAdapter_8c77,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if OverflowCheckedBinopOp::IsCommutative(kind)
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
        {
            return Self::turboshaft_ReduceOverflowCheckedBinop_V_Word_V_Word_Kind_WordRepresentation_8477b(
                this, right, left, kind, rep,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // constant folding
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            let mut k1: i32 = 0;
            let mut k2: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut k2)
            {
                let mut overflow = false;
                let mut res: i32 = 0;
                match kind {
                    overflow_checked_binop_op_kind::kSignedAdd => {
                        overflow = SignedAddOverflow32(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedMul => {
                        overflow = SignedMulOverflow32(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedSub => {
                        overflow = SignedSubOverflow32(k1, k2, &raw mut res);
                    }
                    _ => {}
                }
                return V::<Tuple_Word_Word32>::new_T::<Word32Pair>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_b0cf>,
                >::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<
                    WordWithBits<32>,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        res,
                    ),
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        overflow as i32,
                    ),
                ));
            }
        } else {
            let mut k1: isize = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchIntegralWord64Constant(V::<Any>::new_T::<Word>(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord64Constant(V::<Any>::new_T::<Word>(right), &raw mut k2)
            {
                let mut overflow = false;
                let mut res: isize = 0;
                match kind {
                    overflow_checked_binop_op_kind::kSignedAdd => {
                        overflow = SignedAddOverflow64(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedMul => {
                        overflow = SignedMulOverflow64(k1, k2, &raw mut res);
                    }
                    overflow_checked_binop_op_kind::kSignedSub => {
                        overflow = SignedSubOverflow64(k1, k2, &raw mut res);
                    }
                    _ => {}
                }
                return V::<Tuple_Word_Word32>::new_T::<Tuple_Word64_Word32>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<
                        WordWithBits<64>,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_isize_62a11(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            res,
                        ),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if op_eq(
            kind,
            <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                &overflow_checked_binop_op_kind::kSignedAdd,
                &overflow_checked_binop_op_kind::kSignedSub,
            ),
        ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<Word>(right))
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<
                Word,
            >(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                left,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                ),
            );
        }
        if kind == overflow_checked_binop_op_kind::kSignedMul {
            let mut k: isize = 0;
            if (*(*this).matcher_).MatchIntegralWordConstant(V::<Any>::new_T::<Word>(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, false as i32));
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, false as i32));
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntSubCheckOverflow_V_Word_V_Word_WordRepresentation_236ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), left, rep);
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntAddCheckOverflow_V_Word_V_Word_WordRepresentation_3b44a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, left, rep);
                }
            }
        }
        if kind == overflow_checked_binop_op_kind::kSignedAdd && left.base.op_eq(right.base) {
            let mut amount: u16 = 0;
            // UntagSmi(x) + UntagSmi(x)  =>  (x, false)
            // (where UntagSmi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<WordWithBits<32>>(
                V::<Any>::new_T::<Word>(left),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::<Tuple_Word_Word32>::new_T::<Word32Pair>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_b0cf>,
                >::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<
                    WordWithBits<32>,
                >(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    x,
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    ),
                ));
            }
            // t1 = UntagSmi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where UntagSmi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind: WordBinopOp_Kind = 0;
            let mut t1 = V::<WordWithBits<32>>::new();
            let mut tk = V::<WordWithBits<32>>::new();
            if OperationMatcher::MatchWordBinop_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<Word>(left),
                ValueMatch_Word32_1::new(&raw mut t1),
                ValueMatch_Word32_1::new(&raw mut tk),
                OptionMatch::<u8>::detail_new_T_a1719(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::detail_new_T_ce95b(WordRepresentation::Word32()),
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<WordWithBits<32>>(
                    V::<Any>::new_T::<WordWithBits<32>>(t1),
                    &raw mut x,
                    WordRepresentation::Word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher_)
                        .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            word_binop_op_kind::kBitwiseAnd
                            | word_binop_op_kind::kBitwiseOr
                            | word_binop_op_kind::kBitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_MakeTuple_T_V_Word32_4334_ea9ed::<Word>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBinop_V_Word_V_Word_Kind_WordRepresentation_93a28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, V::<Word>::new_T::<WordWithBits<32>>(x), V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k << 1)), bitwise_op_kind, WordRepresentation::Word32()), AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::<Tuple_Word_Word32>::new_OpIndex(UniformReducerAdapter_8c77::ReduceOverflowCheckedBinop_V_Word_V_Word_efc3(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWord64AddSub128Binop_V_Word64_V_Word64_V_Word64_V_Word64_Kind_61c0d(
        this: *mut Self,
        al: V<WordWithBits<64>>,
        ah: V<WordWithBits<64>>,
        bl: V<WordWithBits<64>>,
        bh: V<WordWithBits<64>>,
        kind: Word64AddSub128BinopOp_Kind,
    ) -> V<Word64Pair> {
        if ShouldSkipOptimizationStep() {
            return V::<Word64Pair>::new_OpIndex(UniformReducerAdapter_8c77::ReduceWord64AddSub128Binop_V_Word64_eaa6(
                this as *mut UniformReducerAdapter_8c77,
                al,
                ah,
                bl,
                bh,
                kind,
            ));
        }
        if kind == word64_add_sub128_binop_op_kind::kAdd {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Add3_V_Word64_V_Word64_V_Word64_e102a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Add3_V_Word64_V_Word64_V_Word64_e102a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, al, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested));
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::<Word64Pair>::new_OpIndex(UniformReducerAdapter_8c77::ReduceWord64AddSub128Binop_V_Word64_eaa6(
            this as *mut UniformReducerAdapter_8c77,
            al,
            ah,
            bl,
            bh,
            kind,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComparison_V_Any_V_Any_Kind_RegisterRepresentation_f97a4(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if ShouldSkipOptimizationStep() {
            return V::<WordWithBits<32>>::new_OpIndex(
                UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
                    this as *mut UniformReducerAdapter_8c77,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if kind == comparison_op_kind::kEqual {
            return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_4d728(
                this, left, right, rep,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(left)));
            right =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(right)));
        }
        if left.base.op_eq(right.base)
            && !op_eq_62f8(
                rep,
                turboshaft_any_of_2aecf::<RegisterRepresentation, __tuple_impl_dae1>::new_RegisterRepresentation_ref(
                    &RegisterRepresentation::Float32(),
                    &RegisterRepresentation::Float64(),
                ),
            )
            && op_eq_any_of_Kind_Kind_Kind_Kind(
                kind,
                <turboshaft_any_of_0a92f<u8>>::new(
                    &comparison_op_kind::kUnsignedLessThanOrEqual,
                    &comparison_op_kind::kSignedLessThanOrEqual,
                    &comparison_op_kind::kUnsignedLessThan,
                    &comparison_op_kind::kSignedLessThan,
                ),
            )
        {
            match kind {
                comparison_op_kind::kEqual => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                comparison_op_kind::kUnsignedLessThanOrEqual | comparison_op_kind::kSignedLessThanOrEqual => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kSignedLessThan => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
                _ => {}
            }
        }
        // constant folding
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
            && (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
        {
            match rep.value() {
                0 | 1 => {
                    if op_eq(
                        kind,
                        <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                            &comparison_op_kind::kSignedLessThan,
                            &comparison_op_kind::kSignedLessThanOrEqual,
                        ),
                    ) {
                        let mut k1: isize = 0;
                        let mut k2: isize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                        ) && (*(*this).matcher_).MatchIntegralWordConstant(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                        ) {
                            match kind {
                                comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 < k2) as i32),
                                comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 <= k2) as i32),
                                comparison_op_kind::kEqual | comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                                _ => {}
                            }
                        }
                    } else {
                        let mut k1: usize = 0;
                        let mut k2: usize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                comparison_op_kind::kUnsignedLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 < k2) as i32),
                                comparison_op_kind::kUnsignedLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 <= k2) as i32),
                                comparison_op_kind::kEqual | comparison_op_kind::kSignedLessThan | comparison_op_kind::kSignedLessThanOrEqual => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                                _ => {}
                            }
                        }
                    }
                }
                2 => {
                    let mut k1 = 0.0f32;
                    let mut k2 = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                        && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                    {
                        match kind {
                            comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_b0cf>,
                            >::turboshaft_Word32Constant_i32_52881(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                    .base_GraphVisitor_161e
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 < k2) as i32,
                            ),
                            comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_b0cf>,
                            >::turboshaft_Word32Constant_i32_52881(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                    .base_GraphVisitor_161e
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 <= k2) as i32,
                            ),
                            comparison_op_kind::kEqual
                            | comparison_op_kind::kUnsignedLessThan
                            | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                3 => {
                    let mut k1 = 0.0f64;
                    let mut k2 = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                        && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                    {
                        match kind {
                            comparison_op_kind::kSignedLessThan => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_b0cf>,
                            >::turboshaft_Word32Constant_i32_52881(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                    .base_GraphVisitor_161e
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 < k2) as i32,
                            ),
                            comparison_op_kind::kSignedLessThanOrEqual => return AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_b0cf>,
                            >::turboshaft_Word32Constant_i32_52881(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                    .base_GraphVisitor_161e
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 <= k2) as i32,
                            ),
                            comparison_op_kind::kEqual
                            | comparison_op_kind::kUnsignedLessThan
                            | comparison_op_kind::kUnsignedLessThanOrEqual => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, RegisterRepresentation::Float64().base)
            && Self::IsFloat32ConvertedToFloat64(this, left)
            && Self::IsFloat32ConvertedToFloat64(this, right)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Self::turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a6efd(this, V::<FloatWithBits<64>>::Cast_T::<Any>(left)).base, Self::turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a6efd(this, V::<FloatWithBits<64>>::Cast_T::<Any>(right)).base, kind, RegisterRepresentation::Float32());
        }
        if rep.base.IsWord() {
            let rep_w = WordRepresentation::new_RegisterRepresentation(rep);
            if kind == comparison_op_kind::kUnsignedLessThanOrEqual {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.MaxUnsignedValue()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        1,
                    );
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_d0e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep_w)), rep_w.base);
                }
            }
            if kind == comparison_op_kind::kUnsignedLessThan {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.MaxUnsignedValue()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut k1: u16 = 0;
            let mut k2: u16 = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                right,
                &raw mut y,
                rep_w,
                &raw mut k2,
            ) && k1 == k2
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x.base, y.base, kind, rep_w.base);
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word>::new();
            let mut k1: u16 = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(left))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w).base, kind, rep_w.base);
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                right,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(left, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(right))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w).base, x.base, kind, rep_w.base);
                }
            }
            // Map 64bit to 32bit comparisons.
            if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                let mut left_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                let mut right_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                    && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                {
                    if op_ne_bool_bool_0(&raw const left_sign_extended, &true)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let SetSigned =
                            MachineOptimizationReducer_ReduceComparison_Lambda::<EmitProjectionReducer_c39a> {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left))).base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right))).base, MachineOptimizationReducer_ReduceComparison_Lambda::<EmitProjectionReducer_c39a>::call(&raw const SetSigned, kind, false), WordRepresentation::Word32().base);
                    } else if op_ne_bool_bool_0(&raw const left_sign_extended, &false)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Comparison_OpIndex_OpIndex_Kind_RegisterRepresentation_a4250(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left))).base, Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right))).base, kind, WordRepresentation::Word32().base);
                    }
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceShift_V_Word_V_Word32_Kind_WordRepresentation_533d3(
        this: *mut Self,
        mut left: V<Word>,
        right: V<WordWithBits<32>>,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if ShouldSkipOptimizationStep() {
            return V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::ReduceShift_V_Word_V_Word32_0e14(
                this as *mut UniformReducerAdapter_8c77,
                left,
                right,
                kind,
                rep,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut amount)
            {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros
                    | shift_op_kind::kShiftRightArithmetic
                    | shift_op_kind::kShiftRightLogical
                    | shift_op_kind::kShiftLeft => {
                        'case: {
                            'case2: {
                                'case3: {
                                    match kind {
                                        shift_op_kind::kShiftRightArithmeticShiftOutZeros => {}
                                        shift_op_kind::kShiftRightArithmetic => break 'case3,
                                        shift_op_kind::kShiftRightLogical => break 'case2,
                                        _ => break 'case,
                                    }
                                    if CountTrailingZeros_isize_64(c_signed) < amount {
                                        // This assumes that we never hoist operations to before their
                                        // original place in the control flow.
                                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Unreachable_96e6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base);
                                        return V::<Word>::Invalid();
                                    }
                                }
                                match rep.value() {
                                    0 => return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (c_signed as i32).wrapping_shr(amount))),
                                    1 => return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word64Constant_isize_62a11(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, c_signed.wrapping_shr(amount))),
                                    _ => {}
                                }
                            }
                            match rep.value() {
                                0 => {
                                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_b0cf>,
                                    >::turboshaft_Word32Constant_u32_3df69(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (c_unsigned as u32).wrapping_shr(amount),
                                    ));
                                }
                                1 => {
                                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_b0cf>,
                                    >::turboshaft_Word64Constant_usize_654fc(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        c_unsigned.wrapping_shr(amount),
                                    ));
                                }
                                _ => {}
                            }
                        }
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, c_unsigned.wrapping_shl(amount), rep);
                    }
                    shift_op_kind::kRotateRight | shift_op_kind::kRotateLeft => {
                        if kind == shift_op_kind::kRotateRight {
                            match rep.value() {
                                0 => {
                                    return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_b0cf>,
                                    >::turboshaft_Word32Constant_u32_3df69(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        RotateRight32(c_unsigned as u32, amount),
                                    ));
                                }
                                1 => {
                                    return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitter_b0cf>,
                                    >::turboshaft_Word64Constant_usize_654fc(
                                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        RotateRight64(c_unsigned, amount as usize),
                                    ));
                                }
                                _ => {}
                            }
                        }
                        match rep.value() {
                            0 => {
                                return V::<Word>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_b0cf>,
                                >::turboshaft_Word32Constant_u32_3df69(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    RotateLeft32(c_unsigned as u32, amount),
                                ));
                            }
                            1 => {
                                return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_b0cf>,
                                >::turboshaft_Word64Constant_usize_654fc(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    RotateLeft64(c_unsigned, amount as usize),
                                ));
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher_)
            .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut amount)
            && 0 <= amount
            && amount < rep.base.base.bit_width() as i32
        {
            if amount == 0 {
                return left;
            }
            if kind == shift_op_kind::kShiftLeft {
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                let mut k: i32 = 0;
                let mut x = V::<Word>::new();
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmeticShiftOutZeros_V_Word_ConstOrV_Word32_u32_WordRepresentation_9bf98(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftLeft_V_Word_ConstOrV_Word32_u32_WordRepresentation_6849f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(l.wrapping_sub(k) as u32), rep);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher_).MatchConstantRightShift::<Word>(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, rep.MaxUnsignedValue().wrapping_shl(k as u32), rep), rep);
                }
            }
            if op_eq(
                kind,
                <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    shift_op_kind::kShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::IsBit(this, x) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), x, rep);
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 8 && Self::IsInt8(this, x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 16 && Self::IsInt16(this, x) {
                        return x;
                    }
                }
            }
            // Fold consecutive right shifts of the same kind:
            //   (x >> a) >> b  =>  x >> (a + b)  if a + b < rep.bit_width()
            // For arithmetic shifts we also handle the
            // `kShiftRightArithmeticShiftOutZeros` variant: this kind requires that
            // the shifted-out bits are zero, which we cannot in general prove for a
            // composed shift. So if either input is plain `kShiftRightArithmetic`
            // we demote the result to plain `kShiftRightArithmetic`; only when both
            // inputs are `kShiftRightArithmeticShiftOutZeros` do we keep that kind.
            // Mixing logical and arithmetic shifts is unsafe (different sign
            // behaviour for the bits between `a` and `a+b`), so we only fold
            // logical+logical and arithmetic+arithmetic.
            if op_eq_Kind_Kind_Kind_Kind(
                kind,
                turboshaft_any_of_da08d::<ShiftOp_Kind, __tuple_impl_42e2>::new_Kind_ref(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    &shift_op_kind::kShiftRightLogical,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut inner_kind: ShiftOp_Kind = 0;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
                    V::<Any>::new_T::<Word>(left),
                    &raw mut x,
                    &raw mut inner_kind,
                    &raw mut inner_rep,
                    &raw mut inner_amount,
                ) && op_eq_MaybeRegisterRepresentation(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.base.base.bit_width() as i32
                {
                    let inner_is_arith = inner_kind == shift_op_kind::kShiftRightArithmetic
                        || inner_kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    let outer_is_arith = kind == shift_op_kind::kShiftRightArithmetic
                        || kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    if inner_is_arith && outer_is_arith {
                        let combined_kind: ShiftOp_Kind = if inner_kind
                            == shift_op_kind::kShiftRightArithmeticShiftOutZeros
                            && kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros
                        {
                            shift_op_kind::kShiftRightArithmeticShiftOutZeros
                        } else {
                            shift_op_kind::kShiftRightArithmetic
                        };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_6a03b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32), combined_kind, rep);
                    }
                    if inner_kind == shift_op_kind::kShiftRightLogical && kind == shift_op_kind::kShiftRightLogical {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_6a03b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32), shift_op_kind::kShiftRightLogical, rep);
                    }
                    // Mixed logical/arithmetic: skip for safety.
                }
            }
        }
        // Drop an explicit mask of the shift amount when the machine instruction
        // masks it the same way anyway:  x << (y & 31)  =>  x << y.  Any mask that
        // keeps the low five bits works, not just 0x1f exactly: the extra bits it
        // leaves set are discarded by the machine's own masking.
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && SupportedOperations::word32_shift_is_safe()
        {
            let kShiftMask: usize = 31;
            let mut amount = V::<WordWithBits<32>>::new();
            let mut mask: usize = 0;
            if OperationMatcher::MatchBitwiseAndWithConstant_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::Word32(),
            ) && (mask & kShiftMask) == kShiftMask
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_6a03b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new_Word32(amount), kind, rep);
            }
        }
        V::<Word>::new_OpIndex(UniformReducerAdapter_8c77::ReduceShift_V_Word_V_Word32_0e14(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranch_OpIndex_Block_ptr_Block_ptr_BranchHint_d40e0(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_OpIndex(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Goto_Block_ptr_ed14d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                        if_true
                    } else {
                        if_false
                    },
                );
                return V::<None_>::Invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            {
                rt::local!(new_condition, __Cr_optional_15d95<OpIndex>);
                __Cr_optional_15d95::<OpIndex>::ctor_V_Word32_0(
                    new_condition,
                    &mut Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_642fd(
                        this,
                        V::<WordWithBits<32>>::new_OpIndex(condition),
                        &raw mut negated,
                    ),
                );
                if (*new_condition).__Cr_to_bool_const_b2e93() {
                    if negated {
                        __Cr_swap_T_T_41_4e003::<*mut Block>(&raw mut if_true, &raw mut if_false);
                        hint = NegateBranchHint(hint);
                    }
                    return Self::turboshaft_ReduceBranch_OpIndex_Block_ptr_Block_ptr_BranchHint_d40e0(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base,
                        *__Cr_optional_15d95::<OpIndex>::__Cr_value_f7c19(new_condition),
                        if_true,
                        if_false,
                        hint,
                    );
                }
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceBranch_OpIndex_304a(
            this as *mut UniformReducerAdapter_8c77,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_8d405(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() {
            return V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceDeoptimizeIf_V_Word32_90a7(
                this as *mut UniformReducerAdapter_8c77,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
        if decision.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeParameters_ptr_937f4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V::<None_>::Invalid();
        }
        let mut new_condition =
            Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_642fd(this, condition, &raw mut negated);
        if new_condition.__Cr_to_bool_const_b2e93() {
            Self::turboshaft_ReduceDeoptimizeIf_V_Word32_V_EagerFrameState_bool_DeoptimizeParam_8d405(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base,
                *optional_V_Word32::__Cr_value_f7c19(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceDeoptimizeIf_V_Word32_90a7(
                this as *mut UniformReducerAdapter_8c77,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_abbd0(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WasmTrap_OptionalV_EagerFrameState_TrapId_c99b2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, frame_state, trap_id);
                }
                // `TrapIf` doesn't produce a value.
                return V::<None_>::Invalid();
            }
            let mut new_condition =
                Self::turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_642fd(this, condition, &raw mut negated);
            if new_condition.__Cr_to_bool_const_b2e93() {
                return Self::turboshaft_ReduceTrapIf_V_Word32_OptionalV_EagerFrameState_bool_TrapId_abbd0(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base,
                    *optional_V_Word32::__Cr_value_f7c19(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceTrapIf_V_Word32_24c9(
            this as *mut UniformReducerAdapter_8c77,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSelect_V_Word32_V_Any_V_Any_RegisterRepresentation_Bra_fe74d(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V<Any> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(cond));
            if decision.__Cr_to_bool_const_b2e93() {
                return *if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                    &raw mut vtrue
                } else {
                    &raw mut vfalse
                };
            }
        }
        V::<Any>::new_OpIndex(UniformReducerAdapter_8c77::ReduceSelect_V_Word32_V_Any_a86e(
            this as *mut UniformReducerAdapter_8c77,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStaticAssert_V_Word32_i8_ptr_f2298(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        source: *const i8,
    ) -> V<None_> {
        'no_change: {
            let mut decision = Self::MatchBoolConstant(this, V::<Any>::new_T::<WordWithBits<32>>(condition));
            if decision.__Cr_to_bool_const_b2e93() {
                if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V::<None_>::Invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V::<None_>::new_OpIndex(
            UniformReducerAdapter_8c77::turboshaft_ReduceStaticAssert_V_Word32_const_i8_ptr_V_Word32_i8_ptr_147_598db(
                this as *mut UniformReducerAdapter_8c77,
                condition,
                source,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSwitch_V_Word32_Vector_Case_Block_ptr_BranchHint_10cee(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: base_Vector_02473<SwitchOp_Case>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher_)
                .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<WordWithBits<32>>(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Goto_Block_ptr_ed14d(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*if_value).destination,
                        );
                        return V::<None_>::new();
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Goto_Block_ptr_ed14d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    default_case,
                );
                return V::<None_>::new();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceSwitch_V_Word32_c093(
            this as *mut UniformReducerAdapter_8c77,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_39632(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V<None_> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if stored_rep.SizeInBytes() <= 4 {
                value = Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::new_OpIndex(value)).base;
            }
            index = OptionalOpIndex::new_OpIndex(Self::turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_3fa85(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_Enum() {
                1 | 0 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_f1c49(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u8::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_f1c49(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u16::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_f1c49(
                        this,
                        V::<Word>::new_OpIndex(value),
                        u32::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_4d841 }, { OpMaskT_WordBinopOp_323b::turboshaft_value_e86b7 }>(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base = (*(*this).matcher_).Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_13189(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::<None_>::Invalid();
            }
            return V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceStore_OpIndex_77b6(
                this as *mut UniformReducerAdapter_8c77,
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
        V::<None_>::new_OpIndex(UniformReducerAdapter_8c77::ReduceStore_OpIndex_77b6(
            this as *mut UniformReducerAdapter_8c77,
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
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_9bce2(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_scale: u8,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::new_OpIndex(Self::turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_3fa85(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base() && !index.base.valid() {
                    let mut left = V::<WordWithBits<64>>::new();
                    let mut right = V::<WordWithBits<64>>::new();
                    if OperationMatcher::MatchWordAdd_Word64(
                        (*this).matcher_,
                        V::<Any>::new_OpIndex(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::WordPtr(),
                    ) && Self::TryAdjustOffset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher_).Get(V_AnyOrNone::new_T::<WordWithBits<64>>(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base() && !kind.is_atomic() && !index.base.valid() {
                let base = (*(*this).matcher_)
                    .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                        V_AnyOrNone::new_OpIndex(base_idx),
                    );
                if !base.is_null()
                    && op_eq(
                        (*base).kind,
                        <turboshaft_any_of_2aecf<u8>>::new_Kind_ref(
                            &constant_op_kind::kHeapObject,
                            &constant_op_kind::kCompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map_) && op_eq_ab0f(loaded_rep, turboshaft_any_of_2aecf::<MemoryRepresentation, __tuple_impl_b8aa>::new_MemoryRepresentation_ref(&MemoryRepresentation::TaggedPointer(), &MemoryRepresentation::AnyTagged())) {
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        if !(*this).broker.is_null() {
                            rt::local!(scope, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(scope, (*this).broker, true);
                            let _scope = rt::guard(scope);
                            let map = TryMakeRef_Map_Tagged_Map((*this).broker, HeapObject::map(ConstantOp::handle(base).internal_op_arrow_const_3ce6b().op_arrow()), <Flags<u32>>::base_new_fa6b1());
                            if Self::MapLoadCanBeConstantFolded(this, map) {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_HeapConstant_Map_Handle_Map_2471_3579b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, MapRef::object(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(&mut map.compiler_op_arrow_const_e229c()))).base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String_, length_)
                        && crate::src::compiler::turboshaft::representations::op_eq(
                            loaded_rep,
                            MemoryRepresentation::Uint32(),
                        )
                    {
                        if !(*this).broker.is_null() {
                            rt::local!(scope, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(scope, (*this).broker, true);
                            let _scope_2 = rt::guard(scope);
                            let ref_ = TryMakeRef_HeapObject(
                                (*this).broker,
                                ConstantOp::handle(base),
                                <Flags<u32>>::base_new_fa6b1(),
                            );
                            if ref_.has_value()
                                && ObjectRef::IsString(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                                    &mut ref_.compiler_op_arrow_const_7a341(),
                                ) as *const ObjectRef)
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, StringRef::length(&ObjectRef::AsString(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(&mut ref_.compiler_op_arrow_const_7a341()) as *const ObjectRef))).base;
                            }
                        }
                    }
                    // TODO(dmercadier): consider constant-folding other accesses, in
                    // particular for constant objects (ie, if
                    // base->handle()->InReadOnlySpace() is true). We have to be a bit
                    // careful though, because loading could be invalid (since we could
                    // be in unreachable code). (all objects have a map, so loading the map
                    // should always be safe, regardless of whether we are generating
                    // unreachable code or not)
                }
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_4d841 }, { OpMaskT_WordBinopOp_323b::turboshaft_value_e86b7 }>(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base = (*(*this).matcher_).Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_ad4f9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter_8c77::ReduceLoad_OpIndex_aada(
                this as *mut UniformReducerAdapter_8c77,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapter_8c77::ReduceLoad_OpIndex_aada(
            this as *mut UniformReducerAdapter_8c77,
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
    pub unsafe fn turboshaft_ReduceSimd256Extract128Lane_V_Simd256_u8_371af(
        this: *mut Self,
        input: V<WordWithBits<256>>,
        lane: u8,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let constant_input = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::turboshaft_opcode_643fe },
            >(Assembler_GraphVisitor_01e4::Get(
                Self::Asm::<Assembler_GraphVisitor_01e4>(this),
                input.base,
            ));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Simd128Constant_u8_ptr_b1045(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, __Cr_array_b7f31::<u8, 32>::data_const(&raw const (*constant_input).value)),
                1 => return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Simd128Constant_u8_ptr_b1045(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, __Cr_array_b7f31::<u8, 32>::op_index_const(&raw const (*constant_input).value, (kSimd256Size / 2) as usize)),
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        V::<WordWithBits<128>>::new_OpIndex(
            UniformReducerAdapter_8c77::turboshaft_ReduceSimd256Extract128Lane_V_Simd256_u8_V_Simd256_u8_147_5c37e(
                this as *mut UniformReducerAdapter_8c77,
                input,
                lane,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_4d728(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if left.base.op_eq(right.base) && !rep.base.IsFloat() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                1,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(left)));
            right =
                V::<Any>::new_T::<Word>(Self::TryRemoveWord32ToWord64Conversion(this, V::<Word>::Cast_T::<Any>(right)));
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
            && !(*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
        {
            return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_4d728(
                this, right, left, rep,
            );
        }
        if (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(right))
        {
            if (*(*this).matcher_)
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Any>(left))
            {
                // k1 == k2  =>  k
                match rep.value() {
                    0 | 1 => {
                        let mut k1: usize = 0;
                        let mut k2: usize = 0;
                        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            left,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                            right,
                            WordRepresentation::new_RegisterRepresentation(rep),
                            &raw mut k2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            rt::local!(unparked, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(unparked, (*this).broker, true);
                            let _unparked = rt::guard(unparked);
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (o1.base.address() == o2.base.address()) as i32);
                        }
                    }
                    2 => {
                        let mut k1 = 0.0f32;
                        let mut k2 = 0.0f32;
                        if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                    }
                    3 => {
                        let mut k1 = 0.0f64;
                        let mut k2 = 0.0f64;
                        if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (k1 == k2) as i32);
                        }
                    }
                    4 => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            rt::local!(unparked, UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(unparked, (*this).broker, true);
                            let _unparked_2 = rt::guard(unparked);
                            if IsString_Tagged_HeapObject(o1.internal_op_deref_const_34859())
                                && IsString_Tagged_HeapObject(o2.internal_op_deref_const_34859())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 1);
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (o1.base.address() == o2.base.address()) as i32);
                        }
                        if (Self::TryMatchHeapObject(this, left, 0) && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_dc9b0 }, { OpMaskT_ConstantOp_d798::turboshaft_value_a739c }>(V_AnyOrNone::new_T::<Any>(right))) || (Self::TryMatchHeapObject(this, right, 0) && (*(*this).matcher_).turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_dc9b0 }, { OpMaskT_ConstantOp_d798::turboshaft_value_a739c }>(V_AnyOrNone::new_T::<Any>(left))) {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0);
                        }
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            if rep.base.IsWord() {
                let rep_w = WordRepresentation::new_RegisterRepresentation(rep);
                // x - y == 0  =>  x == y
                let mut x = V::<Word>::new();
                let mut y = V::<Word>::new();
                if OperationMatcher::MatchWordSub_Word((*this).matcher_, left, &raw mut x, &raw mut y, rep_w)
                    && (*(*this).matcher_).MatchZero(right)
                {
                    return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_4d728(
                        this,
                        V::<Any>::new_T::<Word>(x),
                        V::<Any>::new_T::<Word>(y),
                        rep,
                    );
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V::<Word>::new();
                let mut x = V::<Word>::new();
                let mut mask_op = V::<Word>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::MatchBitwiseAnd_Word(
                    (*this).matcher_,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher_).MatchConstantRightShift::<Word>(
                    V::<Any>::new_T::<Word>(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    V::<Any>::new_T::<Word>(mask_op),
                    rep_w,
                    &raw mut mask,
                    std::ptr::null_mut::<isize>(),
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && mask <= rep.base.MaxUnsignedValue().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.MaxUnsignedValue().wrapping_shr(shift_amount as u32)
                {
                    return Self::turboshaft_ReduceCompareEqual_V_Any_V_Any_RegisterRepresentation_4d728(this, V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordBitwiseAnd_V_Word_V_Word_WordRepresentation_a58e3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, x, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, mask.wrapping_shl(shift_amount as u32), rep_w), rep_w)), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, k.wrapping_shl(shift_amount as u32), rep_w)), rep_w.base);
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V::<Word>::new();
                let mut k1: u16 = 0;
                let mut k2: isize = 0;
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros::<Word>(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut k1,
                ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                    && Self::CountLeadingSignBits(k2, rep_w) > k1
                    && (*(*(*this).matcher_).Get(V_AnyOrNone::new_T::<Any>(left))).saturated_use_count.Is(0)
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_d0e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(x), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, Unsigned_isize(k2).wrapping_shl(k1 as u32), rep_w)), rep_w.base);
                }
                // Map 64bit to 32bit equals.
                if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                    let mut left_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                    let mut right_sign_extended = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                    if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                        && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                    {
                        if op_eq_bool_bool_0(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_d0e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, V::<Any>::new_T::<WordWithBits<32>>(Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(left)))), V::<Any>::new_T::<WordWithBits<32>>(Self::turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(this, V::<Word>::new_T::<WordWithBits<64>>(V::<WordWithBits<64>>::Cast_T::<Any>(right)))), WordRepresentation::Word32().base);
                        }
                    }
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            comparison_op_kind::kEqual,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_TryAdjustIndex_i32_OpIndex_ptr_Operation_ref_u8_608ac(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(maybe_constant) {
            return false;
        }
        let constant = Operation::Cast_const::<ConstantOp>(maybe_constant);
        if op_ne_MaybeRegisterRepresentation((*constant).rep.base, WordRepresentation::WordPtr().base.base)
            || !ConstantOp::IsIntegral(constant)
        {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_index: isize = 0;
        if !SignedAddOverflow64(offset as isize, diff.wrapping_shl(element_scale as u32), &raw mut new_index) {
            *index = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntPtrConstant_isize_576d8(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                new_index,
            )
            .base;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMemoryIndex_OpIndex_i32_ptr_u8_ptr_3fa85(
        this: *mut Self,
        mut index: OpIndex,
        offset: *mut i32,
        element_scale: *mut u8,
    ) -> OpIndex {
        while index.valid() {
            let index_op = (*(*this).matcher_).Get(V_AnyOrNone::new_OpIndex(index));
            if Self::TryAdjustOffset(this, offset, index_op, *element_scale) {
                index = OpIndex::Invalid();
                *element_scale = 0;
            } else if Self::turboshaft_TryAdjustIndex_i32_OpIndex_ptr_Operation_ref_u8_608ac(
                this,
                *offset,
                &raw mut index,
                index_op,
                *element_scale,
            ) {
                *element_scale = 0;
                *offset = 0;
                // This function cannot optimize the index further since at this point
                // it's just a WordPtrConstant.
                return index;
            } else {
                let shift_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                    ShiftOp,
                    { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
                >(index_op);
                if !shift_op.is_null() {
                    if (*shift_op).kind == shift_op_kind::kShiftLeft
                        && Self::TryAdjustElementScale(this, element_scale, ShiftOp::right(shift_op).base)
                    {
                        index = ShiftOp::left::<Word>(shift_op).base;
                        continue;
                    }
                } else {
                    let binary_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                        WordBinopOp,
                        { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
                    >(index_op);
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `Change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if (*binary_op).kind == word_binop_op_kind::kAdd
                            && Self::TryAdjustOffset(
                                this,
                                offset,
                                (*(*this).matcher_).Get(V_AnyOrNone::new_T::<Word>(WordBinopOp::right_Word(binary_op))),
                                *element_scale,
                            )
                        {
                            index = WordBinopOp::left_Word(binary_op).base;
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
    pub unsafe fn turboshaft_UndoFloat32ToFloat64Conversion_V_Float64_a6efd(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<FloatWithBits<32>> {
        let mut input = V::<FloatWithBits<32>>::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            V::<Any>::new_T::<FloatWithBits<64>>(value),
            <ValueMatch<FloatWithBits<32>>>::new(&raw mut input),
            OptionMatch::<u8>::detail_new_T_ce95b(change_op_kind::kFloatConversion),
            OptionMatch::<u8>::new(),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Float32()),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(V::<Any>::new_T::<FloatWithBits<64>>(value), &raw mut c)
            && DoubleToFloat32(c) as f64 == c
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Float32Constant_f32_63f3a(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                DoubleToFloat32(c),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_UndoWord32ToWord64Conversion_V_Word_b2742(
        this: *mut Self,
        value: V<Word>,
    ) -> V<WordWithBits<32>> {
        let op = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ChangeOp, { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>(V_AnyOrNone::new_T::<Word>(value));
        if !op.is_null() {
            return V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(ChangeOp::input::<
                UntaggedUnion<Word, Float>,
            >(op));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_u32_3df69(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstantOp::word32((*(*this).matcher_).Cast::<ConstantOp>(V_AnyOrNone::new_T::<Word>(value))),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_f1c49(
        this: *mut Self,
        value: V<Word>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<Word>::new();
        let mut mask = V::<Word>::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::MatchBitwiseAnd_Word(
            (*this).matcher_,
            V::<Any>::new_T::<Word>(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<Word>(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::turboshaft_ReduceWithTruncation_V_Word_usize_WordRepresentation_f1c49(
                    this,
                    input,
                    truncation_mask,
                    rep,
                );
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<Word>::new();
        let mut right_shift_kind: ShiftOp_Kind = 0;
        let mut left_shift_input = V::<Word>::new();
        if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
            V::<Any>::new_T::<Word>(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::IsRightShift(right_shift_kind)
            && (*(*this).matcher_).MatchConstantShift_Word(
                V::<Any>::new_T::<Word>(left_shift),
                &raw mut left_shift_input,
                shift_op_kind::kShiftLeft,
                value_rep,
                &raw mut left_shift_amount,
            )
            && (value_rep.MaxUnsignedValue().wrapping_shr(right_shift_amount as u32) & truncation_mask)
                == truncation_mask
        {
            if left_shift_amount == right_shift_amount {
                return left_shift_input;
            } else if left_shift_amount < right_shift_amount {
                let shift_amount =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        right_shift_amount.wrapping_sub(left_shift_amount),
                    );
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_6a03b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left_shift_input, ConstOrV_Word32_u32::new_Word32(shift_amount), right_shift_kind, value_rep);
            } else if left_shift_amount > right_shift_amount {
                let shift_amount =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Constant_i32_52881(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        left_shift_amount.wrapping_sub(right_shift_amount),
                    );
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_6a03b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left_shift_input, ConstOrV_Word32_u32::new_Word32(shift_amount), shift_op_kind::kShiftLeft, value_rep);
            }
        }
        value
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_9aa4e(
        this: *mut Self,
        left: V<Word>,
        right: isize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), left, rep);
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / MinSignedValue  =>  left == MinSignedValue
        if right == rep.MinSignedValue() {
            let equal_op = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Equal_V_Any_V_Any_RegisterRepresentation_d0e1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, V::<Any>::new_T::<Word>(left), V::<Any>::new_T::<Word>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, right as usize, rep)), rep.base);
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base) {
                return V::<Word>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_410c6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(equal_op)));
            } else {
                return V::<Word>::new_T::<WordWithBits<32>>(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep), Self::turboshaft_ReduceSignedDiv_V_Word_isize_WordRepresentation_9aa4e(this, left, Abs_isize(right) as isize, rep), rep);
        }
        let mut quotient = left;
        if IsPowerOfTwo_isize(right) {
            let shift = WhichPowerOfTwo_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_5ea0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
            }
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)), rep);
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, left, rep);
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_5ea0d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(shift), rep);
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul =
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_c39a> { this_: this, left };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_c39a>::turboshaft_call_i32_i32_WordRepresentation_const_3122_7a030(&raw const LowerToMul, right as i32, WordRepresentation::Word32())
        } else {
            MachineOptimizationReducer_ReduceSignedDiv_Lambda::<EmitProjectionReducer_c39a>::turboshaft_call_isize_isize_WordRepresentation_const_3122_64a71(&raw const LowerToMul, right, WordRepresentation::Word64())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceUnsignedDiv_V_Word_usize_WordRepresentation_cbe78(
        this: *mut Self,
        mut left: V<Word>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if IsPowerOfTwo_usize(right) {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right) as u32), rep);
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = CountTrailingZeros_usize_64(right);
        left = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, left, ConstOrV_Word32_u32::new(shift), rep);
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_c39a> {
            this_: this,
            left,
            shift,
        };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_c39a>::turboshaft_call_u32_u32_WordRepresentation_const_3167_fda7e(&raw const LowerToMul, right as u32, WordRepresentation::Word32())
        } else {
            MachineOptimizationReducer_ReduceUnsignedDiv_Lambda::<EmitProjectionReducer_c39a>::turboshaft_call_usize_usize_WordRepresentation_const_3167_7ad5b(&raw const LowerToMul, right, WordRepresentation::Word64())
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceBranchCondition_V_Word32_bool_ptr_642fd(
        this: *mut Self,
        mut condition: V<WordWithBits<32>>,
        negated: *mut bool,
    ) -> optional_V_Word32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchEqual_Word32(
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
            ) && (*(*this).matcher_).MatchZero(V::<Any>::new_T::<WordWithBits<32>>(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if OperationMatcher::MatchWordSub_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::Word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8bb6(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(left), ConstOrV_Word32_u32::new_Word32(right));
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher_).MatchEqual_Word32(
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut left,
                &raw mut right,
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                let mut mask = V::<WordWithBits<32>>::new();
                let mut k1: u32 = 0;
                let mut k2: u32 = 0;
                if OperationMatcher::MatchBitwiseAnd_Word32(
                    (*this).matcher_,
                    V::<Any>::new_T::<WordWithBits<32>>(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::Word32(),
                ) && (*(*this).matcher_)
                    .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(mask), &raw mut k1)
                    && (*(*this).matcher_)
                        .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(right), &raw mut k2)
                    && k1 == k2
                    && IsPowerOfTwo_u32(k1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V::<WordWithBits<32>>::new();
            let mut k2_index = V::<WordWithBits<32>>::new();
            let mut x = V::<WordWithBits<32>>::new();
            let mut k1_int: i32 = 0;
            let mut k1: u32 = 0;
            let mut k2: u32 = 0;
            if OperationMatcher::MatchBitwiseAnd_Word32(
                (*this).matcher_,
                V::<Any>::new_T::<WordWithBits<32>>(condition),
                &raw mut shift,
                &raw mut k2_index,
                WordRepresentation::Word32(),
            ) && (*(*this).matcher_).MatchConstantRightShift::<WordWithBits<32>>(
                V::<Any>::new_T::<WordWithBits<32>>(shift),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut k1_int,
            ) && (*(*this).matcher_)
                .MatchIntegralWord32Constant_u32_ptr(V::<Any>::new_T::<WordWithBits<32>>(k2_index), &raw mut k2)
            {
                k1 = k1_int as u32;
                if k1 <= CountLeadingZeros_u32_32(k2) && (k2 as usize).wrapping_shl(k1) <= u32::MAX as usize {
                    return optional_V_Word32::__Cr_new_T_389_124fd(AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b1c91(&raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(x), ConstOrV_Word32_u32::new(k2.wrapping_shl(k1))));
                }
            }
            // Select(x, true, false) => x
            let select = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<SelectOp, { OperationT::<SelectOp>::turboshaft_opcode_f3805 }>(V_AnyOrNone::new_T::<WordWithBits<32>>(condition));
            if !select.is_null() {
                let mut left_val = Self::MatchBoolConstant(this, SelectOp::vtrue(select));
                let mut right_val = Self::MatchBoolConstant(this, SelectOp::vfalse(select));
                if left_val.__Cr_to_bool_const_b2e93() && right_val.__Cr_to_bool_const_b2e93() {
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val)
                        == *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return optional_V_Word32::__Cr_new_T_389_124fd(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_b0cf>,
                        >::turboshaft_Word32Constant_i32_52881(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_01e4>(this))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val) as i32,
                        ));
                    }
                    if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut left_val) == false {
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
        if reduced {
            optional_V_Word32::__Cr_new_T_389_124fd(condition)
        } else {
            optional_V_Word32::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }
}

impl MachineOptimizationReducer_ReduceSignedDiv_Lambda<EmitProjectionReducer_2ea3> {
    #[inline]
    pub unsafe fn turboshaft_call_i32_i32_WordRepresentation_const_3122_2a338(
        this: *const Self,
        right: i32,
        rep: WordRepresentation,
    ) -> V<Word> {
        let magic = SignedDivisionByConstant_i32(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntMulOverflownBits_V_Word_V_Word_WordRepresentation_94854(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, (*this).left, rep);
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_d8351(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(magic.shift), rep), sign_bit, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_call_isize_isize_WordRepresentation_const_3122_d2fd2(
        this: *const Self,
        right: isize,
        rep: WordRepresentation,
    ) -> V<Word> {
        let magic = SignedDivisionByConstant_isize(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_IntMulOverflownBits_V_Word_V_Word_WordRepresentation_94854(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, (*this).left, rep);
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_d8351(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(magic.shift), rep), sign_bit, rep)
    }
}

impl MachineOptimizationReducer_ReduceSignedDiv_Lambda<EmitProjectionReducer_c39a> {
    #[inline]
    pub unsafe fn turboshaft_call_i32_i32_WordRepresentation_const_3122_7a030(
        this: *const Self,
        right: i32,
        rep: WordRepresentation,
    ) -> V<Word> {
        let magic = SignedDivisionByConstant_i32(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntMulOverflownBits_V_Word_V_Word_WordRepresentation_4b530(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, (*this).left, rep);
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_5ea0d(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(magic.shift), rep), sign_bit, rep)
    }

    #[inline]
    pub unsafe fn turboshaft_call_isize_isize_WordRepresentation_const_3122_64a71(
        this: *const Self,
        right: isize,
        rep: WordRepresentation,
    ) -> V<Word> {
        let magic = SignedDivisionByConstant_isize(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_IntMulOverflownBits_V_Word_V_Word_WordRepresentation_4b530(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, (*this).left, rep);
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightArithmetic_V_Word_ConstOrV_Word32_u32_WordRepresentation_5ea0d(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(magic.shift), rep), sign_bit, rep)
    }
}

impl MachineOptimizationReducer_ReduceUnsignedDiv_Lambda<EmitProjectionReducer_2ea3> {
    #[inline]
    pub unsafe fn turboshaft_call_u32_u32_WordRepresentation_const_3167_059f1(
        this: *const Self,
        right: u32,
        rep: WordRepresentation,
    ) -> V<Word> {
        let mag = UnsignedDivisionByConstant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_UintMulOverflownBits_V_Word_V_Word_WordRepresentation_54900(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, mag.multiplier as usize, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, quotient, rep), ConstOrV_Word32_u32::new(1), rep), quotient, rep), ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(mag.shift), rep);
        }
        quotient
    }

    #[inline]
    pub unsafe fn turboshaft_call_usize_usize_WordRepresentation_const_3167_38f91(
        this: *const Self,
        right: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        let mag = UnsignedDivisionByConstant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_UintMulOverflownBits_V_Word_V_Word_WordRepresentation_54900(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordConstant_usize_WordRepresentation_44c24(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, mag.multiplier, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_fe7d1(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_59d76(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, (*this).left, quotient, rep), ConstOrV_Word32_u32::new(1), rep), quotient, rep), ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_2364>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_2a0c9(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_2ea3>::Asm::<Assembler_GraphVisitor_edd0>((*this).this_)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(mag.shift), rep);
        }
        quotient
    }
}

impl MachineOptimizationReducer_ReduceUnsignedDiv_Lambda<EmitProjectionReducer_c39a> {
    #[inline]
    pub unsafe fn turboshaft_call_u32_u32_WordRepresentation_const_3167_fda7e(
        this: *const Self,
        right: u32,
        rep: WordRepresentation,
    ) -> V<Word> {
        let mag = UnsignedDivisionByConstant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_UintMulOverflownBits_V_Word_V_Word_WordRepresentation_fc1fc(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, mag.multiplier as usize, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, quotient, rep), ConstOrV_Word32_u32::new(1), rep), quotient, rep), ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(mag.shift), rep);
        }
        quotient
    }

    #[inline]
    pub unsafe fn turboshaft_call_usize_usize_WordRepresentation_const_3167_7ad5b(
        this: *const Self,
        right: usize,
        rep: WordRepresentation,
    ) -> V<Word> {
        let mag = UnsignedDivisionByConstant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_UintMulOverflownBits_V_Word_V_Word_WordRepresentation_fc1fc(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordConstant_usize_WordRepresentation_23e07(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, mag.multiplier, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordAdd_V_Word_V_Word_WordRepresentation_4af09(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_WordSub_V_Word_V_Word_WordRepresentation_50134(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, (*this).left, quotient, rep), ConstOrV_Word32_u32::new(1), rep), quotient, rep), ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter_b0cf>>::turboshaft_ShiftRightLogical_V_Word_ConstOrV_Word32_u32_WordRepresentation_7d711(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducer_c39a>::Asm::<Assembler_GraphVisitor_01e4>((*this).this_)).base_GraphVisitor_161e.base.base.base.base.base.base.base, quotient, ConstOrV_Word32_u32::new(mag.shift), rep);
        }
        quotient
    }
}
