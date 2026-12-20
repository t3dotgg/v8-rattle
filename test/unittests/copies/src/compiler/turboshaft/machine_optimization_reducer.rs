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
use crate::src::base::bits::{
    CountTrailingZeros64, CountTrailingZeros_usize_64, IsPowerOfTwo_usize, RotateLeft32, RotateLeft64, RotateRight32,
    RotateRight64, SignedAddOverflow32, SignedAddOverflow64, SignedDiv32, SignedDiv64, SignedMod32, SignedMod64,
    SignedMulHigh32, SignedMulHigh64, SignedMulOverflow32, SignedMulOverflow64, SignedSubOverflow32,
    SignedSubOverflow64, UnsignedDiv32, UnsignedDiv64, UnsignedMod32, UnsignedMod64, UnsignedMulHigh32,
    UnsignedMulHigh64, WhichPowerOfTwo_usize,
};
use crate::src::base::division_by_constant::{UnsignedDivisionByConstant_u32, UnsignedDivisionByConstant_usize};
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::bit_cast_f64_usize;
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector_OpIndex_8;
use crate::src::base::vector::Vector_Case;
use crate::src::common::globals::{BranchHint, branch_hint, kSimd256Size};
use crate::src::compiler::common_operator::{DeoptimizeParameters, NegateBranchHint, TrapId};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::globals::kMaxDoubleRepresentableInt64;
use crate::src::compiler::heap_refs::{
    MapRef, ObjectRef, OptionalHeapObjectRef_ArrowOperatorHelper, OptionalMapRef, OptionalMapRef_ArrowOperatorHelper,
    StringRef,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, TryMakeRef_HeapObject, TryMakeRef_Map_Tagged_Map, UnparkedScopeIfNeeded,
};
use crate::src::compiler::turboshaft::assembler::ConditionWithHint;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV_EagerFrameState, V_Any,
    V_AnyOrNone, V_EagerFrameState, V_Float, V_Float32, V_Float64, V_None_, V_Simd128, V_Simd256, V_Tuple_Word_Word32,
    V_Untagged, V_Word, V_Word32, V_Word64, V_Word64Pair,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::BitfieldCheck;
use crate::src::compiler::turboshaft::operation_matcher::{
    OperationMatcher, OptionMatch_Assumption, OptionMatch_RegisterRepresentation, OptionMatch_WordRepresentation,
    ValueMatch_Float32_1, ValueMatch_Word32_1, ValueMatch_Word_0, detail_OptionMatch_Kind_60f0b,
    detail_OptionMatch_Kind_e2e4c,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConstantOp, FloatBinopOp, FloatBinopOp_Kind,
    FloatUnaryOp, FloatUnaryOp_Kind, LoadOp, LoadOp_Kind, Operation, OperationT_PhiOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOp_Kind, PhiOp, ProjectionOp, SelectOp, SelectOp_Implementation, ShiftOp, ShiftOp_Kind,
    SupportedOperations, TaggedBitcastOp, TaggedBitcastOp_Kind, Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind,
    WordBinopOp, WordBinopOp_Kind, WordUnaryOp_Kind, change_op_kind, comparison_op_kind, constant_op_kind,
    float_binop_op_kind, float_unary_op_kind, overflow_checked_binop_op_kind, shift_op_kind, tagged_bitcast_op_kind,
    word64_add_sub128_binop_op_kind, word_binop_op_kind, word_unary_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, op_eq,
    op_eq_MaybeRegisterRepresentation, op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, all_of_3d57, any_of_0832, any_of_InstanceType_f14b, any_of_Kind_Kind_Kind, any_of_beef,
    any_of_i32_i32_i32, multi_Kind_cbd3, op_eq_62f8, op_eq_InstanceType_5380, op_eq_Kind_Kind_Kind_Kind, op_eq_ab0f,
    op_eq_f8e0, op_eq_isize_i32_i32_i32, turboshaft_any_of_Kind_Kind_2ebf2, turboshaft_any_of_Kind_Kind_3a4e8,
    turboshaft_any_of_Kind_Kind_Kind_Kind_2541b, turboshaft_any_of_Kind_Kind_Kind_Kind_d330f,
    turboshaft_any_of_Kind_Kind_b47f9, turboshaft_any_of_Kind_Kind_bdbcf, turboshaft_any_of_Kind_Kind_f3bdb,
    turboshaft_any_of_Kind_Kind_f8d86,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_b4953,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_cea17,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_07a1d,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_96590,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_a225e,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_eff3f,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::{
    CountLeadingSignBits_isize, CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountPopulation_u32,
    CountPopulation_usize, CountTrailingZeros_isize_64, CountTrailingZeros_u32_32, IsPowerOfTwo_isize,
    IsPowerOfTwo_u32, ReverseBytes_u32, ReverseBytes_usize, Unsigned_isize, WhichPowerOfTwo_isize,
};
use crate::src::copies::base::division_by_constant::{SignedDivisionByConstant_i32, SignedDivisionByConstant_isize};
use crate::src::copies::base::flags::GetOrCreateDataFlags;
use crate::src::copies::base::macros::bit_cast_usize_Float64;
use crate::src::copies::lib::__optional::comparison::{op_eq_bool_bool_0, op_ne_bool_bool_0};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_BitfieldCheck_220bb, optional_AtomicMemoryOrder, optional_OpIndex, optional_V_Word,
    optional_V_Word32, optional_bool,
};
use crate::src::copies::lib::__utility::swap::{
    __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189, swap_const_ShiftOp_ptr,
};
use crate::src::copies::lib::array::array_u8_32;
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::numbers::conversions::{DoubleToFloat32, DoubleToFloat32_NoInline, DoubleToInt32_NoInline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::{HeapObject, IsString_Tagged_HeapObject};
use crate::src::objects::instance_type::{BIG_INT_BASE_TYPE, HEAP_NUMBER_TYPE, ODDBALL_TYPE};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{Abs_isize, JSMax_f32, JSMax_f64, JSMin_f32, JSMin_f64, Modulo};
use crate::test_::unittests::copies::src::base::container_utils::{
    base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_77e35,
    base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_e1731,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_af8c, AssemblerOpInterface_af8c_ControlFlowHelper_IfState, AssemblerOpInterface_d6e9,
    AssemblerOpInterface_d6e9_ControlFlowHelper_IfState, Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_edd0,
    EmitProjectionReducer_2ea3, EmitProjectionReducer_c39a,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_6d30;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_8c77, UniformReducerAdapter_cbd2,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_2c3b, VariableReducer_ec7f,
};
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_c419 {
    pub base: EmitProjectionReducer_2ea3,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    // Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_2ea3::ctor(this as *mut EmitProjectionReducer_2ea3);
        (*this).broker = PipelineData::broker(Assembler_GraphVisitor_edd0::data(Self::Asm(this)));
        (*this).matcher_ = AssemblerOpInterface_d6e9::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
        );
        (*this).ensure_deterministic_nan = PipelineData::is_wasm(Assembler_GraphVisitor_edd0::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_2ea3::dtor(this as *mut EmitProjectionReducer_2ea3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_9b84 {
    pub base: EmitProjectionReducer_c39a,
    pub broker: *mut JSHeapBroker,
    pub matcher_: *const OperationMatcher,
    // Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_c39a::ctor(this as *mut EmitProjectionReducer_c39a);
        (*this).broker = PipelineData::broker(Assembler_GraphVisitor_01e4::data(Self::Asm(this)));
        (*this).matcher_ = AssemblerOpInterface_af8c::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
        );
        (*this).ensure_deterministic_nan = PipelineData::is_wasm(Assembler_GraphVisitor_01e4::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_c39a::dtor(this as *mut EmitProjectionReducer_c39a); }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_edd0 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_edd0
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_01e4 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_01e4
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceChange(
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
            input = V_Untagged::new_Word(Self::TryRemoveWord32ToWord64Conversion(
                this,
                V_Word::new_Word64(V_Word64::Cast_Untagged(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.IsWord()
            && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                V_Any::new_Untagged(input),
                WordRepresentation::new_RegisterRepresentation(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_Kind_cbd3(kind, from, to) {
                139 => {
                    return V_Untagged::new_Word64(AssemblerOpInterface_d6e9::Word64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as i32 as isize,
                    ));
                }
                138 => {
                    return V_Untagged::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as u32 as usize,
                    ));
                }
                269 => {
                    return V_Untagged::new_Float32(AssemblerOpInterface_d6e9::Float32Constant_Float32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        Float32::FromBits(value as u32),
                    ));
                }
                413 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant_Float64(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        Float64::FromBits(value),
                    ));
                }
                390 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as i32 as f64,
                    ));
                }
                406 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as isize as f64,
                    ));
                }
                391 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as u32 as f64,
                    ));
                }
                28 => {
                    return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        value as u32,
                    ));
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    Float32::get_scalar(&raw const value) as f64,
                ));
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    value.get_bits(),
                ));
            }
        }
        let mut value = Float64::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float64().base)
            && (*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float32().base)
            {
                return V_Untagged::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    DoubleToFloat32_NoInline(Float64::get_scalar(&raw const value)),
                ));
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base)
            {
                return V_Untagged::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    bit_cast_usize_Float64(&raw const value),
                ));
            }
            if kind == change_op_kind::kSignedFloatTruncateOverflowToMin {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= kMaxDoubleRepresentableInt64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V_Untagged::new_Word64(AssemblerOpInterface_d6e9::Word64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        result,
                    ));
                }
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        result,
                    ));
                }
            }
            if kind == change_op_kind::kJSFloatTruncate
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    DoubleToInt32_NoInline(Float64::get_scalar(&raw const value)),
                ));
            }
            if kind == change_op_kind::kExtractHighHalf {
                return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    (value.get_bits() >> 32) as u32,
                ));
            }
            if kind == change_op_kind::kExtractLowHalf {
                return V_Untagged::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    value.get_bits() as u32,
                ));
            }
        }
        let mut value = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    value as f64,
                ));
            }
        }
        let input_op: *const Operation = (*(*this).matcher_).Get(V_AnyOrNone::new_Untagged(input));
        let change_op = Operation::TryCast_ChangeOp_const(input_op);
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, to.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, from.base)
                && ChangeOp::IsReversibleBy(change_op, kind, Self::signalling_nan_possible)
            {
                return ChangeOp::input_Untagged(change_op);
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
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceChange(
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
            input = V_Untagged::new_Word(Self::TryRemoveWord32ToWord64Conversion(
                this,
                V_Word::new_Word64(V_Word64::Cast_Untagged(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.IsWord()
            && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                V_Any::new_Untagged(input),
                WordRepresentation::new_RegisterRepresentation(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_Kind_cbd3(kind, from, to) {
                139 => {
                    return V_Untagged::new_Word64(AssemblerOpInterface_af8c::Word64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as i32 as isize,
                    ));
                }
                138 => {
                    return V_Untagged::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as u32 as usize,
                    ));
                }
                269 => {
                    return V_Untagged::new_Float32(AssemblerOpInterface_af8c::Float32Constant_Float32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        Float32::FromBits(value as u32),
                    ));
                }
                413 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant_Float64(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        Float64::FromBits(value),
                    ));
                }
                390 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as i32 as f64,
                    ));
                }
                406 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as isize as f64,
                    ));
                }
                391 => {
                    return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as u32 as f64,
                    ));
                }
                28 => {
                    return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        value as u32,
                    ));
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    Float32::get_scalar(&raw const value) as f64,
                ));
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    value.get_bits(),
                ));
            }
        }
        let mut value = Float64::new();
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float64().base)
            && (*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float32().base)
            {
                return V_Untagged::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    DoubleToFloat32_NoInline(Float64::get_scalar(&raw const value)),
                ));
            }
            if kind == change_op_kind::kBitcast
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base)
            {
                return V_Untagged::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    bit_cast_usize_Float64(&raw const value),
                ));
            }
            if kind == change_op_kind::kSignedFloatTruncateOverflowToMin {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= kMaxDoubleRepresentableInt64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V_Untagged::new_Word64(AssemblerOpInterface_af8c::Word64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        result,
                    ));
                }
                if op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        result,
                    ));
                }
            }
            if kind == change_op_kind::kJSFloatTruncate
                && op_eq_MaybeRegisterRepresentation(to.base, WordRepresentation::Word32().base.base)
            {
                return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    DoubleToInt32_NoInline(Float64::get_scalar(&raw const value)),
                ));
            }
            if kind == change_op_kind::kExtractHighHalf {
                return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    (value.get_bits() >> 32) as u32,
                ));
            }
            if kind == change_op_kind::kExtractLowHalf {
                return V_Untagged::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    value.get_bits() as u32,
                ));
            }
        }
        let mut value = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(from.base, RegisterRepresentation::Float32().base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Untagged(input), &raw mut value)
        {
            if kind == change_op_kind::kFloatConversion
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Float64().base)
            {
                return V_Untagged::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    value as f64,
                ));
            }
        }
        let input_op: *const Operation = (*(*this).matcher_).Get(V_AnyOrNone::new_Untagged(input));
        let change_op = Operation::TryCast_ChangeOp_const(input_op);
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, to.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, from.base)
                && ChangeOp::IsReversibleBy(change_op, kind, Self::signalling_nan_possible)
            {
                return ChangeOp::input_Untagged(change_op);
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
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceBitcastWord32PairToFloat64(
        this: *mut Self,
        hi_word32: V_Word32,
        lo_word32: V_Word32,
    ) -> V_Float64 {
        if ShouldSkipOptimizationStep() {
            return V_Float64::new_OpIndex(
                UniformReducerAdapter_cbd2::ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32(
                    this as *mut UniformReducerAdapter_cbd2,
                    hi_word32,
                    lo_word32,
                ),
            );
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(hi_word32), &raw mut hi)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface_d6e9::Float64Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                bit_cast_f64_usize(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V_Float64::new_OpIndex(UniformReducerAdapter_cbd2::ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32(
            this as *mut UniformReducerAdapter_cbd2,
            hi_word32,
            lo_word32,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceBitcastWord32PairToFloat64(
        this: *mut Self,
        hi_word32: V_Word32,
        lo_word32: V_Word32,
    ) -> V_Float64 {
        if ShouldSkipOptimizationStep() {
            return V_Float64::new_OpIndex(
                UniformReducerAdapter_8c77::ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32(
                    this as *mut UniformReducerAdapter_8c77,
                    hi_word32,
                    lo_word32,
                ),
            );
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(hi_word32), &raw mut hi)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface_af8c::Float64Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                bit_cast_f64_usize(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V_Float64::new_OpIndex(UniformReducerAdapter_8c77::ReduceBitcastWord32PairToFloat64_V_Word32_V_Word32(
            this as *mut UniformReducerAdapter_8c77,
            hi_word32,
            lo_word32,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceTaggedBitcast(
        this: *mut Self,
        input: V_Any,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> V_Any {
        if ShouldSkipOptimizationStep() {
            return V_Any::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTaggedBitcast_V_Any_93b0(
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
        let input_bitcast: *const TaggedBitcastOp =
            (*(*this).matcher_).TryCast_TaggedBitcastOp(V_AnyOrNone::new_Any(input));
        if !input_bitcast.is_null() {
            if op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::WordPtr(),
            ) && op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::Tagged(),
            ) {
                return V_Any::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast: *const TaggedBitcastOp =
            (*(*this).matcher_).TryCast_TaggedBitcastOp(V_AnyOrNone::new_Any(input));
        if !input_bitcast.is_null()
            && to.base.IsWord()
            && (kind == tagged_bitcast_op_kind::kSmi || (*input_bitcast).kind == tagged_bitcast_op_kind::kSmi)
        {
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, to.base) {
                return V_Any::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, RegisterRepresentation::Word32().base) {
                return V_Any::new_Word64(AssemblerOpInterface_d6e9::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(TaggedBitcastOp::input(input_bitcast)),
                ));
            }
            return V_Any::new_Word32(AssemblerOpInterface_d6e9::TruncateWord64ToWord32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(TaggedBitcastOp::input(input_bitcast)),
            ));
        }
        // Try to constant-fold TaggedBitcast from Word Constant to Word.
        if to.base.IsWord() {
            let cst: *const ConstantOp = (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_Any(input));
            if !cst.is_null() {
                if (*cst).kind == constant_op_kind::kWord32 || (*cst).kind == constant_op_kind::kWord64 {
                    if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                        return V_Any::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V_Any::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst: *const ConstantOp = (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_Any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::IsIntegral(cst)
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Tagged().base)
            {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if (ConstantOp::integral(cst) as u32 as isize & kSmiTagMask) == kSmiTag as isize {
                    return V_Any::new_Smi(AssemblerOpInterface_d6e9::SmiConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        Tagged_Smi::new_usize(ConstantOp::integral(cst)),
                    ));
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if (*cst).kind == constant_op_kind::kSmi {
                if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word32().base) {
                    return V_Any::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        ConstantOp::smi(cst).base.ptr() as u32,
                    ));
                } else if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                    return V_Any::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        ConstantOp::smi(cst).base.ptr(),
                    ));
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTaggedBitcast_V_Any_93b0(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            from,
            to,
            kind,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceTaggedBitcast(
        this: *mut Self,
        input: V_Any,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOp_Kind,
    ) -> V_Any {
        if ShouldSkipOptimizationStep() {
            return V_Any::new_OpIndex(UniformReducerAdapter_8c77::ReduceTaggedBitcast_V_Any_9e5d(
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
        let input_bitcast: *const TaggedBitcastOp =
            (*(*this).matcher_).TryCast_TaggedBitcastOp(V_AnyOrNone::new_Any(input));
        if !input_bitcast.is_null() {
            if op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::WordPtr(),
            ) && op_eq_f8e0(
                all_of_3d57::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::Tagged(),
            ) {
                return V_Any::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast: *const TaggedBitcastOp =
            (*(*this).matcher_).TryCast_TaggedBitcastOp(V_AnyOrNone::new_Any(input));
        if !input_bitcast.is_null()
            && to.base.IsWord()
            && (kind == tagged_bitcast_op_kind::kSmi || (*input_bitcast).kind == tagged_bitcast_op_kind::kSmi)
        {
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, to.base) {
                return V_Any::new_OpIndex(TaggedBitcastOp::input(input_bitcast));
            }
            if op_eq_MaybeRegisterRepresentation((*input_bitcast).from.base, RegisterRepresentation::Word32().base) {
                return V_Any::new_Word64(AssemblerOpInterface_af8c::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_OpIndex(TaggedBitcastOp::input(input_bitcast)),
                ));
            }
            return V_Any::new_Word32(AssemblerOpInterface_af8c::TruncateWord64ToWord32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(TaggedBitcastOp::input(input_bitcast)),
            ));
        }
        // Try to constant-fold TaggedBitcast from Word Constant to Word.
        if to.base.IsWord() {
            let cst: *const ConstantOp = (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_Any(input));
            if !cst.is_null() {
                if (*cst).kind == constant_op_kind::kWord32 || (*cst).kind == constant_op_kind::kWord64 {
                    if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                        return V_Any::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V_Any::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst: *const ConstantOp = (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_Any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::IsIntegral(cst)
                && op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Tagged().base)
            {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if (ConstantOp::integral(cst) as u32 as isize & kSmiTagMask) == kSmiTag as isize {
                    return V_Any::new_Smi(AssemblerOpInterface_af8c::SmiConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        Tagged_Smi::new_usize(ConstantOp::integral(cst)),
                    ));
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if (*cst).kind == constant_op_kind::kSmi {
                if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word32().base) {
                    return V_Any::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        ConstantOp::smi(cst).base.ptr() as u32,
                    ));
                } else if op_eq_MaybeRegisterRepresentation(to.base, RegisterRepresentation::Word64().base) {
                    return V_Any::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        ConstantOp::smi(cst).base.ptr(),
                    ));
                }
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_8c77::ReduceTaggedBitcast_V_Any_9e5d(
            this as *mut UniformReducerAdapter_8c77,
            input,
            from,
            to,
            kind,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceFloatUnary(
        this: *mut Self,
        input: V_Float,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V_Float {
        if ShouldSkipOptimizationStep() {
            return V_Float::new_OpIndex(
                UniformReducerAdapter_cbd2::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
                    this as *mut UniformReducerAdapter_cbd2,
                    input,
                    kind,
                    rep,
                ),
            );
        }
        let mut f32_k = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(input), &raw mut f32_k)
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
                return V_Float::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
        } else {
            let mut f64_k = 0.0f64;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
                && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(input), &raw mut f64_k)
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
                    return V_Float::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V_Float::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        f64::NAN,
                    ));
                }
            }
        }
        V_Float::new_OpIndex(UniformReducerAdapter_cbd2::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceFloatUnary(
        this: *mut Self,
        input: V_Float,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V_Float {
        if ShouldSkipOptimizationStep() {
            return V_Float::new_OpIndex(
                UniformReducerAdapter_8c77::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
                    this as *mut UniformReducerAdapter_8c77,
                    input,
                    kind,
                    rep,
                ),
            );
        }
        let mut f32_k = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(input), &raw mut f32_k)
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
                return V_Float::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
        } else {
            let mut f64_k = 0.0f64;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
                && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(input), &raw mut f64_k)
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
                    return V_Float::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V_Float::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        f64::NAN,
                    ));
                }
            }
        }
        V_Float::new_OpIndex(UniformReducerAdapter_8c77::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
            this as *mut UniformReducerAdapter_8c77,
            input,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceWordUnary(
        this: *mut Self,
        mut input: V_Word,
        kind: WordUnaryOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordUnary_V_Word_Kind_WordRepresentation(
                this as *mut UniformReducerAdapter_cbd2,
                input,
                kind,
                rep,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            input = Self::TryRemoveWord32ToWord64Conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word(input), &raw mut w32_k)
        {
            match kind {
                word_unary_op_kind::kReverseBytes => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        ReverseBytes_u32(w32_k),
                    ));
                }
                word_unary_op_kind::kCountLeadingZeros => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        CountLeadingZeros_u32_32(w32_k),
                    ));
                }
                word_unary_op_kind::kCountTrailingZeros => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        CountTrailingZeros_u32_32(w32_k),
                    ));
                }
                word_unary_op_kind::kPopCount => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        CountPopulation_u32(w32_k),
                    ));
                }
                word_unary_op_kind::kSignExtend8 => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        w32_k as i8 as i32,
                    ));
                }
                word_unary_op_kind::kSignExtend16 => {
                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        w32_k as i16 as i32,
                    ));
                }
                _ => {}
            }
        } else {
            let mut w64_k: usize = 0;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base)
                && (*(*this).matcher_).MatchIntegralWord64Constant_usize_ptr(V_Any::new_Word(input), &raw mut w64_k)
            {
                match kind {
                    word_unary_op_kind::kReverseBytes => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            ReverseBytes_usize(w64_k),
                        ));
                    }
                    word_unary_op_kind::kCountLeadingZeros => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            CountLeadingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kCountTrailingZeros => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            CountTrailingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kPopCount => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            CountPopulation_usize(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend8 => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            w64_k as i8 as isize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend16 => {
                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            w64_k as i16 as isize,
                        ));
                    }
                    _ => {}
                }
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordUnary_V_Word_Kind_WordRepresentation(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceWordUnary(
        this: *mut Self,
        mut input: V_Word,
        kind: WordUnaryOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordUnary_V_Word_Kind_WordRepresentation(
                this as *mut UniformReducerAdapter_8c77,
                input,
                kind,
                rep,
            ));
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            input = Self::TryRemoveWord32ToWord64Conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
            && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word(input), &raw mut w32_k)
        {
            match kind {
                word_unary_op_kind::kReverseBytes => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        ReverseBytes_u32(w32_k),
                    ));
                }
                word_unary_op_kind::kCountLeadingZeros => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        CountLeadingZeros_u32_32(w32_k),
                    ));
                }
                word_unary_op_kind::kCountTrailingZeros => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        CountTrailingZeros_u32_32(w32_k),
                    ));
                }
                word_unary_op_kind::kPopCount => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        CountPopulation_u32(w32_k),
                    ));
                }
                word_unary_op_kind::kSignExtend8 => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        w32_k as i8 as i32,
                    ));
                }
                word_unary_op_kind::kSignExtend16 => {
                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        w32_k as i16 as i32,
                    ));
                }
                _ => {}
            }
        } else {
            let mut w64_k: usize = 0;
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base)
                && (*(*this).matcher_).MatchIntegralWord64Constant_usize_ptr(V_Any::new_Word(input), &raw mut w64_k)
            {
                match kind {
                    word_unary_op_kind::kReverseBytes => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            ReverseBytes_usize(w64_k),
                        ));
                    }
                    word_unary_op_kind::kCountLeadingZeros => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            CountLeadingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kCountTrailingZeros => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            CountTrailingZeros_usize_64(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kPopCount => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            CountPopulation_usize(w64_k) as usize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend8 => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            w64_k as i8 as isize,
                        ));
                    }
                    word_unary_op_kind::kSignExtend16 => {
                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            w64_k as i16 as isize,
                        ));
                    }
                    _ => {}
                }
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordUnary_V_Word_Kind_WordRepresentation(
            this as *mut UniformReducerAdapter_8c77,
            input,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceFloatBinop(
        this: *mut Self,
        lhs: V_Float,
        rhs: V_Float,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> V_Float {
        if ShouldSkipOptimizationStep() {
            return V_Float::new_OpIndex(UniformReducerAdapter_cbd2::ReduceFloatBinop_V_Float_V_Float_3bb0(
                this as *mut UniformReducerAdapter_cbd2,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::IsCommutative(kind)
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(lhs))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::ReduceFloatBinop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut k1 = 0.0f32;
        let mut k2 = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(rhs), &raw mut k2)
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
                return V_Float::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
        }
        let mut k1 = 0.0f64;
        let mut k2 = 0.0f64;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
            && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(rhs), &raw mut k2)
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
                return V_Float::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
            // NaN <op> rhs  =>  NaN (except for Kind::kPower).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Float(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Float(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V_Float::new_Float32(AssemblerOpInterface_d6e9::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Float(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Float(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V_Float::new_Float64(AssemblerOpInterface_d6e9::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(rhs)) {
            if kind == float_binop_op_kind::kMul {
                // lhs * 1  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 2.0) {
                    return AssemblerOpInterface_d6e9::FloatAdd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -1.0) {
                    return AssemblerOpInterface_d6e9::FloatNegate(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        lhs,
                        rep,
                    );
                }
            }
            if kind == float_binop_op_kind::kDiv {
                // lhs / 1  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -1.0) {
                    return AssemblerOpInterface_d6e9::FloatNegate(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && IsPowerOfTwo_usize(Double::new(k as f64).Significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface_d6e9::FloatMul(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                lhs,
                                V_Float::new_OpIndex(AssemblerOpInterface_d6e9::FloatConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && IsPowerOfTwo_usize(Double::new(k).Significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface_d6e9::FloatMul(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                lhs,
                                V_Float::new_OpIndex(AssemblerOpInterface_d6e9::FloatConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    recip,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                }
            }
            if kind == float_binop_op_kind::kMod {
                // x % 0  =>  NaN
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0) {
                    return V_Float::new_OpIndex(AssemblerOpInterface_d6e9::FloatConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if kind == float_binop_op_kind::kSub {
                // lhs - +0.0  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kAdd {
                // lhs + -0.0  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kPower {
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0)
                    || (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V_Float::new_OpIndex(AssemblerOpInterface_d6e9::FloatConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface_d6e9::FloatMul(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let mut result = VariableReducer_2c3b::NewLoopInvariantVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base,
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(AssemblerOpInterface_d6e9_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_d6e9::ControlFlowHelper_EndIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_d6e9::ControlFlowHelper_BindIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new_OpIndex(
                                        AssemblerOpInterface_d6e9::FloatLessThanOrEqual(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_e067
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            lhs.base,
                                            AssemblerOpInterface_d6e9::FloatConstant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_e067
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                -f64::INFINITY,
                                                rep,
                                            ),
                                            rep.base,
                                        ),
                                        branch_hint::kFalse,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_2c3b::SetVariable(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base,
                                    result,
                                    AssemblerOpInterface_d6e9::FloatConstant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        f64::INFINITY,
                                        rep,
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_d6e9::ControlFlowHelper_BindElse(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_2c3b::SetVariable(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base,
                                    result,
                                    AssemblerOpInterface_d6e9::FloatSqrt(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        AssemblerOpInterface_d6e9::FloatAdd(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_e067
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            lhs,
                                            V_Float::new_OpIndex(AssemblerOpInterface_d6e9::FloatConstant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_e067
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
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
                                AssemblerOpInterface_d6e9::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return V_Float::new_OpIndex(VariableReducer_2c3b::GetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base,
                        result,
                    ));
                }
            }
        }
        if !Self::signalling_nan_possible
            && kind == float_binop_op_kind::kSub
            && (*(*this).matcher_).MatchFloat(V_Any::new_Float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V_Float::new();
            let mut b = V_Float::new();
            let mut c = V_Float::new();
            if FloatUnaryOp::IsSupported(float_unary_op_kind::kRoundUp, rep)
                && (*(*this).matcher_).MatchFloatRoundDown(V_Any::new_Float(rhs), &raw mut a, rep)
                && (*(*this).matcher_).MatchFloatSub(V_Any::new_Float(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher_).MatchFloat(V_Any::new_Float(b), -0.0)
            {
                return AssemblerOpInterface_d6e9::FloatRoundUp(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface_d6e9::FloatNegate(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                rhs,
                rep,
            );
        }
        V_Float::new_OpIndex(UniformReducerAdapter_cbd2::ReduceFloatBinop_V_Float_V_Float_3bb0(
            this as *mut UniformReducerAdapter_cbd2,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceFloatBinop(
        this: *mut Self,
        lhs: V_Float,
        rhs: V_Float,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> V_Float {
        if ShouldSkipOptimizationStep() {
            return V_Float::new_OpIndex(UniformReducerAdapter_8c77::ReduceFloatBinop_V_Float_V_Float_f6eb(
                this as *mut UniformReducerAdapter_8c77,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::IsCommutative(kind)
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(lhs))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::ReduceFloatBinop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut k1 = 0.0f32;
        let mut k2 = 0.0f32;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(rhs), &raw mut k2)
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
                return V_Float::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
        }
        let mut k1 = 0.0f64;
        let mut k2 = 0.0f64;
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float64().base.base)
            && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(lhs), &raw mut k1)
            && (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(rhs), &raw mut k2)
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
                return V_Float::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V_Float::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
            // NaN <op> rhs  =>  NaN (except for Kind::kPower).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Float(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat32Constant_Float32_ptr(V_Any::new_Float(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V_Float::new_Float32(AssemblerOpInterface_af8c::Float32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Float(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && kind != float_binop_op_kind::kPower)
                || ((*(*this).matcher_).MatchFloat64Constant_Float64_ptr(V_Any::new_Float(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V_Float::new_Float64(AssemblerOpInterface_af8c::Float64Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Float(rhs)) {
            if kind == float_binop_op_kind::kMul {
                // lhs * 1  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 2.0) {
                    return AssemblerOpInterface_af8c::FloatAdd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -1.0) {
                    return AssemblerOpInterface_af8c::FloatNegate(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        lhs,
                        rep,
                    );
                }
            }
            if kind == float_binop_op_kind::kDiv {
                // lhs / 1  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: FloatNegate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -1.0) {
                    return AssemblerOpInterface_af8c::FloatNegate(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher_).MatchFloat32Constant(V_Any::new_Float(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && IsPowerOfTwo_usize(Double::new(k as f64).Significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface_af8c::FloatMul(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                lhs,
                                V_Float::new_OpIndex(AssemblerOpInterface_af8c::FloatConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && IsPowerOfTwo_usize(Double::new(k).Significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface_af8c::FloatMul(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                lhs,
                                V_Float::new_OpIndex(AssemblerOpInterface_af8c::FloatConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    recip,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                }
            }
            if kind == float_binop_op_kind::kMod {
                // x % 0  =>  NaN
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0) {
                    return V_Float::new_OpIndex(AssemblerOpInterface_af8c::FloatConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if kind == float_binop_op_kind::kSub {
                // lhs - +0.0  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kAdd {
                // lhs + -0.0  =>  lhs
                if !Self::signalling_nan_possible && (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -0.0) {
                    return lhs;
                }
            }
            if kind == float_binop_op_kind::kPower {
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.0)
                    || (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V_Float::new_OpIndex(AssemblerOpInterface_af8c::FloatConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface_af8c::FloatMul(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher_).MatchFloat(V_Any::new_Float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let mut result = VariableReducer_ec7f::NewLoopInvariantVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base,
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(AssemblerOpInterface_af8c_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_af8c::ControlFlowHelper_EndIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_af8c::ControlFlowHelper_BindIf(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new_OpIndex(
                                        AssemblerOpInterface_af8c::FloatLessThanOrEqual(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            lhs.base,
                                            AssemblerOpInterface_af8c::FloatConstant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_161e
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                -f64::INFINITY,
                                                rep,
                                            ),
                                            rep.base,
                                        ),
                                        branch_hint::kFalse,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_ec7f::SetVariable(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base,
                                    result,
                                    AssemblerOpInterface_af8c::FloatConstant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        f64::INFINITY,
                                        rep,
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_af8c::ControlFlowHelper_BindElse(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_ec7f::SetVariable(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base,
                                    result,
                                    AssemblerOpInterface_af8c::FloatSqrt(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        AssemblerOpInterface_af8c::FloatAdd(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            lhs,
                                            V_Float::new_OpIndex(AssemblerOpInterface_af8c::FloatConstant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_161e
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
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
                                AssemblerOpInterface_af8c::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                    return V_Float::new_OpIndex(VariableReducer_ec7f::GetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base,
                        result,
                    ));
                }
            }
        }
        if !Self::signalling_nan_possible
            && kind == float_binop_op_kind::kSub
            && (*(*this).matcher_).MatchFloat(V_Any::new_Float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V_Float::new();
            let mut b = V_Float::new();
            let mut c = V_Float::new();
            if FloatUnaryOp::IsSupported(float_unary_op_kind::kRoundUp, rep)
                && (*(*this).matcher_).MatchFloatRoundDown(V_Any::new_Float(rhs), &raw mut a, rep)
                && (*(*this).matcher_).MatchFloatSub(V_Any::new_Float(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher_).MatchFloat(V_Any::new_Float(b), -0.0)
            {
                return AssemblerOpInterface_af8c::FloatRoundUp(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface_af8c::FloatNegate(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                rhs,
                rep,
            );
        }
        V_Float::new_OpIndex(UniformReducerAdapter_8c77::ReduceFloatBinop_V_Float_V_Float_f6eb(
            this as *mut UniformReducerAdapter_8c77,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceWordBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordBinop_V_Word_V_Word_726a(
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
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
        {
            return Self::ReduceWordBinop(this, right, left, kind, rep);
        }
        // constant folding
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(left),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(right),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                word_binop_op_kind::kAdd => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1.wrapping_add(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kMul => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1.wrapping_mul(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseAnd => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1 & k2,
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseOr => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1 | k2,
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseXor => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1 ^ k2,
                        rep,
                    );
                }
                word_binop_op_kind::kSub => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        k1.wrapping_sub(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMulOverflownBits => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedMulHigh64(k1 as isize, k2 as isize)
                        } else {
                            SignedMulHigh32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedMulOverflownBits => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 {
                            UnsignedMulHigh64(k1, k2)
                        } else {
                            UnsignedMulHigh32(k1 as u32, k2 as u32) as usize
                        },
                        rep,
                    );
                }
                word_binop_op_kind::kSignedDiv => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedDiv64(k1 as isize, k2 as isize)
                        } else {
                            SignedDiv32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedDiv => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 { UnsignedDiv64(k1, k2) } else { UnsignedDiv32(k1 as u32, k2 as u32) as usize },
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMod => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedMod64(k1 as isize, k2 as isize)
                        } else {
                            SignedMod32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedMod => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        if is_64 { UnsignedMod64(k1, k2) } else { UnsignedMod32(k1 as u32, k2 as u32) as usize },
                        rep,
                    );
                }
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kBitwiseAnd
            && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
        {
            let mut right_bitfield = BitfieldCheck::Detect(
                (*this).matcher_,
                Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
                right,
            );
            if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::Detect(
                    (*this).matcher_,
                    Assembler_GraphVisitor_edd0::output_graph(Self::Asm(this)),
                    left,
                );
                if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::TryCombine(
                        __Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut left_bitfield),
                        *__Cr_optional_BitfieldCheck_220bb::op_deref(&raw mut right_bitfield),
                    );
                    if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const combined_bitfield) {
                        let mut source =
                            (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).source;
                        if (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield))
                            .truncate_from_64_bit
                        {
                            source = V_Word::new_Word32(AssemblerOpInterface_d6e9::TruncateWord64ToWord32(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word64_usize::new_Word64(V_Word64::Cast_Word(source)),
                            ));
                        }
                        return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_d6e9::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(source)),
                                ConstOrV_Word32_u32::new(
                                    (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).mask,
                                ),
                            )),
                            ConstOrV_Word32_u32::new(
                                (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).masked_value,
                            ),
                        ));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {MatchIntegralWordConstant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V_Word::new();
            let mut k1 = V_Word::new();
            if WordBinopOp::IsAssociative(kind)
                && OperationMatcher::MatchWordBinop_Word(
                    (*this).matcher_,
                    V_Any::new_Word(left),
                    ValueMatch_Word_0::new(&raw mut a),
                    ValueMatch_Word_0::new(&raw mut k1),
                    detail_OptionMatch_Kind_e2e4c::new_Kind_ref(kind),
                    OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
                )
                && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(k1))
            {
                let mut k2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Word(left))).saturated_use_count.Is(0) {
                    return Self::ReduceWordBinop(this, a, Self::ReduceWordBinop(this, k1, k2, kind, rep), kind, rep);
                }
            }
            match kind {
                word_binop_op_kind::kSub => {
                    // left - k  =>  left + -k
                    return Self::ReduceWordBinop(
                        this,
                        left,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            right_value.wrapping_neg(),
                            rep,
                        ),
                        word_binop_op_kind::kAdd,
                        rep,
                    );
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
                        return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(left)),
                            ConstOrV_Word32_u32::new(0),
                        ));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V_Word::new();
                    let mut y = V_Word::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::MatchBitwiseXor_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher_).MatchIntegralWordConstant(V_Any::new_Word(y), rep, &raw mut k)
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
                    let mut x = V_Word::new();
                    let mut y = V_Word::new();
                    let mut k1: usize = 0;
                    let mut k2 = right_value;
                    if OperationMatcher::MatchBitwiseAnd_Word(
                        (*this).matcher_,
                        V_Any::new_Word(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                        V_Any::new_Word(y),
                        rep,
                        &raw mut k1,
                        std::ptr::null_mut::<isize>(),
                    ) && (k1 | k2) == rep.MaxUnsignedValue()
                    {
                        return AssemblerOpInterface_d6e9::WordBitwiseOr(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            right,
                            rep,
                        );
                    }
                }
                word_binop_op_kind::kMul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
                        return AssemblerOpInterface_d6e9::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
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
                                rep,
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface_d6e9::ShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            left,
                            ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right_value) as u32),
                            rep,
                        );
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
                        let left_ignore_extensions: V_Word = if Self::IsWord32ConvertedToWord64(
                            this,
                            V_Any::new_Word(left),
                            std::ptr::null_mut::<optional_bool>(),
                        ) {
                            V_Word::new_Word32(Self::UndoWord32ToWord64Conversion(this, left))
                        } else {
                            left
                        };
                        let mut a = V_Word::new();
                        let mut b = V_Word::new();
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::Word32(),
                        ) && a.base.op_eq(b.base)
                        {
                            return AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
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
                                rep,
                            );
                        }
                        // CMP & 1  =>  CMP
                        if Self::IsBit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::TryMatchHeapObject(this, V_Any::new_Word(left), 0) {
                            return AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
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
                                rep,
                            );
                        } else if Operation::Is_e94a(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), left.base)) {
                            return AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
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
                    if Self::IsNegativePowerOfTwo(right_value_signed) {
                        let mask = right_value;
                        let K = CountTrailingZeros64(mask) as i32;
                        let mut x = V_Word::new();
                        let mut y = V_Word::new();
                        let mut L: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher_).MatchConstantLeftShift_Word(
                            V_Any::new_Word(left),
                            &raw mut x,
                            rep,
                            &raw mut L,
                        ) && L >= K
                        {
                            return left;
                        }
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut L: usize = 0;
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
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
                                        right,
                                        rep,
                                    ),
                                    AssemblerOpInterface_d6e9::WordConstant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        L,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V_Word::new();
                            let mut x2 = V_Word::new();
                            let mut y1 = V_Word::new();
                            let mut y2 = V_Word::new();
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V_Any::new_Word(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(x2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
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
                                    AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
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
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V_Any::new_Word(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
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
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut K2: i32 = 0;
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V_Any::new_Word(x),
                                &raw mut x1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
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
                                    AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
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
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V_Any::new_Word(y),
                                &raw mut y1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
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
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                        } else if OperationMatcher::MatchWordMul_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut L: usize = 0;
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y),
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
                word_binop_op_kind::kSignedDiv => return Self::ReduceSignedDiv(this, left, right_value_signed, rep),
                word_binop_op_kind::kUnsignedDiv => return Self::ReduceUnsignedDiv(this, left, right_value, rep),
                word_binop_op_kind::kSignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if op_eq_isize_i32_i32_i32(right_value_signed, any_of_i32_i32_i32::new(&0, &1, &-1)) {
                        return AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            0,
                            rep,
                        );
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
                        let m = AssemblerOpInterface_d6e9::ShiftRightLogical(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            AssemblerOpInterface_d6e9::ShiftRightArithmetic(
                                &raw mut (*Self::Asm(this))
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
                                ConstOrV_Word32_u32::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            ConstOrV_Word32_u32::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return AssemblerOpInterface_d6e9::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            AssemblerOpInterface_d6e9::WordBitwiseAnd(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                AssemblerOpInterface_d6e9::WordAdd(
                                    &raw mut (*Self::Asm(this))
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
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterface_d6e9::WordConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    right_value_signed.wrapping_sub(1) as usize,
                                    rep,
                                ),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `IntDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface_d6e9::WordSub(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_d6e9::WordMul(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            AssemblerOpInterface_d6e9::IntDiv(
                                &raw mut (*Self::Asm(this))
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
                                right,
                                rep,
                            ),
                            right,
                            rep,
                        ),
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            0,
                            rep,
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface_d6e9::WordBitwiseAnd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            left,
                            AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                right_value.wrapping_sub(1),
                                rep,
                            ),
                            rep,
                        );
                    }
                    // The `UintDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface_d6e9::WordSub(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_d6e9::WordMul(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            right,
                            AssemblerOpInterface_d6e9::UintDiv(
                                &raw mut (*Self::Asm(this))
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
                                right,
                                rep,
                            ),
                            rep,
                        ),
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kAdd {
            let mut x = V_Word::new();
            let mut y = V_Word::new();
            let mut zero = V_Word::new();
            // (0 - x) + y => y - x
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V_Any::new_Word(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(zero))
            {
                y = right;
                return AssemblerOpInterface_d6e9::WordSub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V_Any::new_Word(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(zero))
            {
                x = left;
                return AssemblerOpInterface_d6e9::WordSub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher_).MatchZero(V_Any::new_Word(left))
            && turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_b4953(
                kind,
                turboshaft_any_of_Kind_Kind_Kind_Kind_2541b::new(
                    &word_binop_op_kind::kSignedDiv,
                    &word_binop_op_kind::kUnsignedDiv,
                    &word_binop_op_kind::kUnsignedMod,
                    &word_binop_op_kind::kSignedMod,
                ),
            )
        {
            return AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        if left.base.op_eq(right.base) {
            let mut x = left;
            match kind {
                word_binop_op_kind::kBitwiseAnd | word_binop_op_kind::kBitwiseOr => return x,
                word_binop_op_kind::kBitwiseXor
                | word_binop_op_kind::kSub
                | word_binop_op_kind::kSignedMod
                | word_binop_op_kind::kUnsignedMod => {
                    return AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        0,
                        rep,
                    );
                }
                word_binop_op_kind::kSignedDiv | word_binop_op_kind::kUnsignedDiv => {
                    let mut zero = AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        0,
                        rep,
                    );
                    let result = AssemblerOpInterface_d6e9::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_d6e9::Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            V_Any::new_Word(left),
                            V_Any::new_Word(zero),
                            rep.base,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    );
                    return AssemblerOpInterface_d6e9::ZeroExtendWord32ToRep(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        result,
                        rep,
                    );
                }
                word_binop_op_kind::kAdd
                | word_binop_op_kind::kMul
                | word_binop_op_kind::kSignedMulOverflownBits
                | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        let mut ror = Self::TryReduceToRor(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional_V_Word::op_deref(&raw mut ror);
        }
        V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWordBinop_V_Word_V_Word_726a(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceWordBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordBinop_V_Word_V_Word_c957(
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
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
        {
            return Self::ReduceWordBinop(this, right, left, kind, rep);
        }
        // constant folding
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(left),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(right),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                word_binop_op_kind::kAdd => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1.wrapping_add(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kMul => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1.wrapping_mul(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseAnd => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1 & k2,
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseOr => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1 | k2,
                        rep,
                    );
                }
                word_binop_op_kind::kBitwiseXor => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1 ^ k2,
                        rep,
                    );
                }
                word_binop_op_kind::kSub => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        k1.wrapping_sub(k2),
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMulOverflownBits => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedMulHigh64(k1 as isize, k2 as isize)
                        } else {
                            SignedMulHigh32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedMulOverflownBits => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 {
                            UnsignedMulHigh64(k1, k2)
                        } else {
                            UnsignedMulHigh32(k1 as u32, k2 as u32) as usize
                        },
                        rep,
                    );
                }
                word_binop_op_kind::kSignedDiv => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedDiv64(k1 as isize, k2 as isize)
                        } else {
                            SignedDiv32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedDiv => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 { UnsignedDiv64(k1, k2) } else { UnsignedDiv32(k1 as u32, k2 as u32) as usize },
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMod => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 {
                            SignedMod64(k1 as isize, k2 as isize)
                        } else {
                            SignedMod32(k1 as i32, k2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                word_binop_op_kind::kUnsignedMod => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        if is_64 { UnsignedMod64(k1, k2) } else { UnsignedMod32(k1 as u32, k2 as u32) as usize },
                        rep,
                    );
                }
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kBitwiseAnd
            && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
        {
            let mut right_bitfield = BitfieldCheck::Detect(
                (*this).matcher_,
                Assembler_GraphVisitor_01e4::output_graph(Self::Asm(this)),
                right,
            );
            if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::Detect(
                    (*this).matcher_,
                    Assembler_GraphVisitor_01e4::output_graph(Self::Asm(this)),
                    left,
                );
                if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::TryCombine(
                        __Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut left_bitfield),
                        *__Cr_optional_BitfieldCheck_220bb::op_deref(&raw mut right_bitfield),
                    );
                    if __Cr_optional_BitfieldCheck_220bb::to_bool(&raw const combined_bitfield) {
                        let mut source =
                            (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).source;
                        if (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield))
                            .truncate_from_64_bit
                        {
                            source = V_Word::new_Word32(AssemblerOpInterface_af8c::TruncateWord64ToWord32(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                ConstOrV_Word64_usize::new_Word64(V_Word64::Cast_Word(source)),
                            ));
                        }
                        return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_af8c::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(source)),
                                ConstOrV_Word32_u32::new(
                                    (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).mask,
                                ),
                            )),
                            ConstOrV_Word32_u32::new(
                                (*__Cr_optional_BitfieldCheck_220bb::op_arrow(&raw mut combined_bitfield)).masked_value,
                            ),
                        ));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {MatchIntegralWordConstant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V_Word::new();
            let mut k1 = V_Word::new();
            if WordBinopOp::IsAssociative(kind)
                && OperationMatcher::MatchWordBinop_Word(
                    (*this).matcher_,
                    V_Any::new_Word(left),
                    ValueMatch_Word_0::new(&raw mut a),
                    ValueMatch_Word_0::new(&raw mut k1),
                    detail_OptionMatch_Kind_e2e4c::new_Kind_ref(kind),
                    OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
                )
                && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(k1))
            {
                let mut k2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Word(left))).saturated_use_count.Is(0) {
                    return Self::ReduceWordBinop(this, a, Self::ReduceWordBinop(this, k1, k2, kind, rep), kind, rep);
                }
            }
            match kind {
                word_binop_op_kind::kSub => {
                    // left - k  =>  left + -k
                    return Self::ReduceWordBinop(
                        this,
                        left,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            right_value.wrapping_neg(),
                            rep,
                        ),
                        word_binop_op_kind::kAdd,
                        rep,
                    );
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
                        return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(left)),
                            ConstOrV_Word32_u32::new(0),
                        ));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V_Word::new();
                    let mut y = V_Word::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::MatchBitwiseXor_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher_).MatchIntegralWordConstant(V_Any::new_Word(y), rep, &raw mut k)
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
                    let mut x = V_Word::new();
                    let mut y = V_Word::new();
                    let mut k1: usize = 0;
                    let mut k2 = right_value;
                    if OperationMatcher::MatchBitwiseAnd_Word(
                        (*this).matcher_,
                        V_Any::new_Word(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                        V_Any::new_Word(y),
                        rep,
                        &raw mut k1,
                        std::ptr::null_mut::<isize>(),
                    ) && (k1 | k2) == rep.MaxUnsignedValue()
                    {
                        return AssemblerOpInterface_af8c::WordBitwiseOr(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            right,
                            rep,
                        );
                    }
                }
                word_binop_op_kind::kMul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                        return AssemblerOpInterface_af8c::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                0,
                                rep,
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface_af8c::ShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            left,
                            ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right_value) as u32),
                            rep,
                        );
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
                        let left_ignore_extensions: V_Word = if Self::IsWord32ConvertedToWord64(
                            this,
                            V_Any::new_Word(left),
                            std::ptr::null_mut::<optional_bool>(),
                        ) {
                            V_Word::new_Word32(Self::UndoWord32ToWord64Conversion(this, left))
                        } else {
                            left
                        };
                        let mut a = V_Word::new();
                        let mut b = V_Word::new();
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::Word32(),
                        ) && a.base.op_eq(b.base)
                        {
                            return AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                0,
                                rep,
                            );
                        }
                        // CMP & 1  =>  CMP
                        if Self::IsBit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::TryMatchHeapObject(this, V_Any::new_Word(left), 0) {
                            return AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                1,
                                rep,
                            );
                        } else if Operation::Is_e94a(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), left.base)) {
                            return AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                    if Self::IsNegativePowerOfTwo(right_value_signed) {
                        let mask = right_value;
                        let K = CountTrailingZeros64(mask) as i32;
                        let mut x = V_Word::new();
                        let mut y = V_Word::new();
                        let mut L: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher_).MatchConstantLeftShift_Word(
                            V_Any::new_Word(left),
                            &raw mut x,
                            rep,
                            &raw mut L,
                        ) && L >= K
                        {
                            return left;
                        }
                        if OperationMatcher::MatchWordAdd_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut L: usize = 0;
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_af8c::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    AssemblerOpInterface_af8c::WordConstant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        L,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V_Word::new();
                            let mut x2 = V_Word::new();
                            let mut y1 = V_Word::new();
                            let mut y2 = V_Word::new();
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V_Any::new_Word(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(x2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    x,
                                    AssemblerOpInterface_af8c::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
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
                            if OperationMatcher::MatchWordMul_Word(
                                (*this).matcher_,
                                V_Any::new_Word(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y2),
                                rep,
                                &raw mut L,
                                std::ptr::null_mut::<isize>(),
                            ) && (L & mask) == L
                            {
                                return AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_af8c::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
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
                            let mut K2: i32 = 0;
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V_Any::new_Word(x),
                                &raw mut x1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    x,
                                    AssemblerOpInterface_af8c::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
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
                            if (*(*this).matcher_).MatchConstantLeftShift_Word(
                                V_Any::new_Word(y),
                                &raw mut y1,
                                rep,
                                &raw mut K2,
                            ) && K2 == K
                            {
                                return AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    AssemblerOpInterface_af8c::WordBitwiseAnd(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                        } else if OperationMatcher::MatchWordMul_Word(
                            (*this).matcher_,
                            V_Any::new_Word(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut L: usize = 0;
                            if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                                V_Any::new_Word(y),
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
                word_binop_op_kind::kSignedDiv => return Self::ReduceSignedDiv(this, left, right_value_signed, rep),
                word_binop_op_kind::kUnsignedDiv => return Self::ReduceUnsignedDiv(this, left, right_value, rep),
                word_binop_op_kind::kSignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if op_eq_isize_i32_i32_i32(right_value_signed, any_of_i32_i32_i32::new(&0, &1, &-1)) {
                        return AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            0,
                            rep,
                        );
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
                        let m = AssemblerOpInterface_af8c::ShiftRightLogical(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            AssemblerOpInterface_af8c::ShiftRightArithmetic(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                left,
                                ConstOrV_Word32_u32::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            ConstOrV_Word32_u32::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return AssemblerOpInterface_af8c::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            AssemblerOpInterface_af8c::WordBitwiseAnd(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                AssemblerOpInterface_af8c::WordAdd(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    left,
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterface_af8c::WordConstant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    right_value_signed.wrapping_sub(1) as usize,
                                    rep,
                                ),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `IntDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface_af8c::WordSub(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_af8c::WordMul(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            AssemblerOpInterface_af8c::IntDiv(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                word_binop_op_kind::kUnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            0,
                            rep,
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if IsPowerOfTwo_usize(right_value) {
                        return AssemblerOpInterface_af8c::WordBitwiseAnd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            left,
                            AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                right_value.wrapping_sub(1),
                                rep,
                            ),
                            rep,
                        );
                    }
                    // The `UintDiv` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface_af8c::WordSub(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_af8c::WordMul(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            right,
                            AssemblerOpInterface_af8c::UintDiv(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                left,
                                right,
                                rep,
                            ),
                            rep,
                        ),
                        rep,
                    );
                }
                word_binop_op_kind::kSignedMulOverflownBits | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        if kind == word_binop_op_kind::kAdd {
            let mut x = V_Word::new();
            let mut y = V_Word::new();
            let mut zero = V_Word::new();
            // (0 - x) + y => y - x
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V_Any::new_Word(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(zero))
            {
                y = right;
                return AssemblerOpInterface_af8c::WordSub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::MatchWordSub_Word(
                (*this).matcher_,
                V_Any::new_Word(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(zero))
            {
                x = left;
                return AssemblerOpInterface_af8c::WordSub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher_).MatchZero(V_Any::new_Word(left))
            && turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_b4953(
                kind,
                turboshaft_any_of_Kind_Kind_Kind_Kind_2541b::new(
                    &word_binop_op_kind::kSignedDiv,
                    &word_binop_op_kind::kUnsignedDiv,
                    &word_binop_op_kind::kUnsignedMod,
                    &word_binop_op_kind::kSignedMod,
                ),
            )
        {
            return AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        if left.base.op_eq(right.base) {
            let mut x = left;
            match kind {
                word_binop_op_kind::kBitwiseAnd | word_binop_op_kind::kBitwiseOr => return x,
                word_binop_op_kind::kBitwiseXor
                | word_binop_op_kind::kSub
                | word_binop_op_kind::kSignedMod
                | word_binop_op_kind::kUnsignedMod => {
                    return AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        0,
                        rep,
                    );
                }
                word_binop_op_kind::kSignedDiv | word_binop_op_kind::kUnsignedDiv => {
                    let mut zero = AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        0,
                        rep,
                    );
                    let result = AssemblerOpInterface_af8c::Word32Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_af8c::Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            V_Any::new_Word(left),
                            V_Any::new_Word(zero),
                            rep.base,
                        )),
                        ConstOrV_Word32_u32::new(0),
                    );
                    return AssemblerOpInterface_af8c::ZeroExtendWord32ToRep(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        result,
                        rep,
                    );
                }
                word_binop_op_kind::kAdd
                | word_binop_op_kind::kMul
                | word_binop_op_kind::kSignedMulOverflownBits
                | word_binop_op_kind::kUnsignedMulOverflownBits => {}
                _ => {}
            }
        }
        let mut ror = Self::TryReduceToRor(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional_V_Word::op_deref(&raw mut ror);
        }
        V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceWordBinop_V_Word_V_Word_c957(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryMatchHeapObject(this: *mut Self, idx: V_Any, depth: i32) -> bool {
        let kMaxDepth: i32 = 2;
        if depth == kMaxDepth {
            return false;
        }
        if (*(*this).matcher_).MatchHeapConstant(idx, std::ptr::null_mut::<Handle_HeapObject>()) {
            return true;
        }
        if (*(*this).matcher_).Is_AllocateOp(V_AnyOrNone::new_Any(idx)) {
            return true;
        }
        if (*(*this).matcher_).Is_b388(V_AnyOrNone::new_Any(idx)) {
            return true;
        }
        // A Phi whose inputs are all HeapObject is itself a HeapObject.
        let phi: *const PhiOp = (*(*this).matcher_).TryCast_a759(V_AnyOrNone::new_Any(idx));
        if !phi.is_null() {
            return base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_e1731(
                OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp),
                &MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda { depth, this_: this },
            );
        }
        // For anything else, assume that it's not a heap object.
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryMatchHeapObject(this: *mut Self, idx: V_Any, depth: i32) -> bool {
        let kMaxDepth: i32 = 2;
        if depth == kMaxDepth {
            return false;
        }
        if (*(*this).matcher_).MatchHeapConstant(idx, std::ptr::null_mut::<Handle_HeapObject>()) {
            return true;
        }
        if (*(*this).matcher_).Is_AllocateOp(V_AnyOrNone::new_Any(idx)) {
            return true;
        }
        if (*(*this).matcher_).Is_b388(V_AnyOrNone::new_Any(idx)) {
            return true;
        }
        // A Phi whose inputs are all HeapObject is itself a HeapObject.
        let phi: *const PhiOp = (*(*this).matcher_).TryCast_a759(V_AnyOrNone::new_Any(idx));
        if !phi.is_null() {
            return base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_77e35(
                OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp),
                &MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda { depth, this_: this },
            );
        }
        // For anything else, assume that it's not a heap object.
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda {
    pub depth: i32,
    pub this_: *mut MachineOptimizationReducer_9b84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda {
    pub depth: i32,
    pub this_: *mut MachineOptimizationReducer_c419,
}

impl MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input: V_Any) -> bool {
        MachineOptimizationReducer_c419::TryMatchHeapObject((*this).this_, input, (*this).depth.wrapping_add(1))
    }
}

impl MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input: V_Any) -> bool {
        MachineOptimizationReducer_9b84::TryMatchHeapObject((*this).this_, input, (*this).depth.wrapping_add(1))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryReduceRorInTree(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> optional_V_Word {
        let kMaxOperands: usize = 8;
        rt::large!(operands, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(operands);
        let _operands = rt::guard(operands);
        rt::large!(worklist, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(worklist);
        let _worklist = rt::guard(worklist);
        SmallVector_OpIndex_8::push_back(worklist, left.base);
        SmallVector_OpIndex_8::push_back(worklist, right.base);
        let mut has_shl: bool = false;
        let mut has_shr: bool = false;
        // Searching for a tree of XORs (or ORs).
        while !SmallVector_OpIndex_8::empty(worklist) && SmallVector_OpIndex_8::size(operands) < kMaxOperands {
            let current_op = *SmallVector_OpIndex_8::back(worklist);
            SmallVector_OpIndex_8::pop_back(worklist, 1);
            let binop: *const WordBinopOp =
                (*(*this).matcher_).TryCast_WordBinopOp(V_AnyOrNone::new_OpIndex(current_op));
            if !binop.is_null() && (*binop).kind == kind {
                SmallVector_OpIndex_8::push_back(worklist, WordBinopOp::right_Word(binop).base);
                SmallVector_OpIndex_8::push_back(worklist, WordBinopOp::left_Word(binop).base);
            } else {
                SmallVector_OpIndex_8::push_back(operands, current_op);
                let shift: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(current_op));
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
            return optional_V_Word::new();
        }
        if SmallVector_OpIndex_8::size(operands) <= 2 {
            return optional_V_Word::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < SmallVector_OpIndex_8::size(operands) {
            'next: {
                let op1 = *SmallVector_OpIndex_8::op_index(operands, i);
                let s1: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j: usize = i.wrapping_add(1);
                while j < SmallVector_OpIndex_8::size(operands) {
                    'next2: {
                        let op2 = *SmallVector_OpIndex_8::op_index(operands, j);
                        let s2: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let mut shl_node: *const ShiftOp = std::ptr::null::<ShiftOp>();
                        let mut shr_node: *const ShiftOp = std::ptr::null::<ShiftOp>();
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
                        if ShiftOp::left_Word(shl_node).base.op_ne(ShiftOp::left_Word(shr_node).base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V_Any::new_Word32(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V_Any::new_Word32(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as i32).wrapping_sub(1) as u32;
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface_d6e9::RotateRight(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ShiftOp::left_Word(shl_node),
                                    ConstOrV_Word32_u32::new_Word32(ShiftOp::right(shr_node)),
                                    rep,
                                );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < SmallVector_OpIndex_8::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface_d6e9::WordBinop(
                                            &raw mut (*Self::Asm(this))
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
                                            V_Word::new_OpIndex(*SmallVector_OpIndex_8::op_index(operands, k)),
                                            kind,
                                            rep,
                                        );
                                    }
                                    k = k.wrapping_add(1);
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !SmallVector_OpIndex_8::empty(worklist) {
                                    result = AssemblerOpInterface_d6e9::WordBinop(
                                        &raw mut (*Self::Asm(this))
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
                                        V_Word::new_OpIndex(*SmallVector_OpIndex_8::back(worklist)),
                                        kind,
                                        rep,
                                    );
                                    SmallVector_OpIndex_8::pop_back(worklist, 1);
                                }
                                return optional_V_Word::new_V_Word_0(result);
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        optional_V_Word::new()
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryReduceRorInTree(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> optional_V_Word {
        let kMaxOperands: usize = 8;
        rt::large!(operands, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(operands);
        let _operands = rt::guard(operands);
        rt::large!(worklist, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(worklist);
        let _worklist = rt::guard(worklist);
        SmallVector_OpIndex_8::push_back(worklist, left.base);
        SmallVector_OpIndex_8::push_back(worklist, right.base);
        let mut has_shl: bool = false;
        let mut has_shr: bool = false;
        // Searching for a tree of XORs (or ORs).
        while !SmallVector_OpIndex_8::empty(worklist) && SmallVector_OpIndex_8::size(operands) < kMaxOperands {
            let current_op = *SmallVector_OpIndex_8::back(worklist);
            SmallVector_OpIndex_8::pop_back(worklist, 1);
            let binop: *const WordBinopOp =
                (*(*this).matcher_).TryCast_WordBinopOp(V_AnyOrNone::new_OpIndex(current_op));
            if !binop.is_null() && (*binop).kind == kind {
                SmallVector_OpIndex_8::push_back(worklist, WordBinopOp::right_Word(binop).base);
                SmallVector_OpIndex_8::push_back(worklist, WordBinopOp::left_Word(binop).base);
            } else {
                SmallVector_OpIndex_8::push_back(operands, current_op);
                let shift: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(current_op));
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
            return optional_V_Word::new();
        }
        if SmallVector_OpIndex_8::size(operands) <= 2 {
            return optional_V_Word::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < SmallVector_OpIndex_8::size(operands) {
            'next: {
                let op1 = *SmallVector_OpIndex_8::op_index(operands, i);
                let s1: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j: usize = i.wrapping_add(1);
                while j < SmallVector_OpIndex_8::size(operands) {
                    'next2: {
                        let op2 = *SmallVector_OpIndex_8::op_index(operands, j);
                        let s2: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_OpIndex(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let mut shl_node: *const ShiftOp = std::ptr::null::<ShiftOp>();
                        let mut shr_node: *const ShiftOp = std::ptr::null::<ShiftOp>();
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
                        if ShiftOp::left_Word(shl_node).base.op_ne(ShiftOp::left_Word(shr_node).base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V_Any::new_Word32(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(
                            V_Any::new_Word32(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as i32).wrapping_sub(1) as u32;
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface_af8c::RotateRight(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ShiftOp::left_Word(shl_node),
                                    ConstOrV_Word32_u32::new_Word32(ShiftOp::right(shr_node)),
                                    rep,
                                );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < SmallVector_OpIndex_8::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface_af8c::WordBinop(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            result,
                                            V_Word::new_OpIndex(*SmallVector_OpIndex_8::op_index(operands, k)),
                                            kind,
                                            rep,
                                        );
                                    }
                                    k = k.wrapping_add(1);
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !SmallVector_OpIndex_8::empty(worklist) {
                                    result = AssemblerOpInterface_af8c::WordBinop(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        result,
                                        V_Word::new_OpIndex(*SmallVector_OpIndex_8::back(worklist)),
                                        kind,
                                        rep,
                                    );
                                    SmallVector_OpIndex_8::pop_back(worklist, 1);
                                }
                                return optional_V_Word::new_V_Word_0(result);
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        optional_V_Word::new()
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryReduceToRor(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> optional_V_Word {
        if !turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
            kind,
            turboshaft_any_of_Kind_Kind_bdbcf::new(&word_binop_op_kind::kBitwiseOr, &word_binop_op_kind::kBitwiseXor),
        ) {
            return optional_V_Word::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::TryReduceRorInTree(this, left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_Word(left));
        if high.is_null() {
            return optional_V_Word::new();
        }
        let mut low: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_Word(right));
        if low.is_null() {
            return optional_V_Word::new();
        }
        if (*low).kind == shift_op_kind::kShiftLeft {
            swap_const_ShiftOp_ptr(&raw mut low, &raw mut high);
        }
        if (*high).kind != shift_op_kind::kShiftLeft || (*low).kind != shift_op_kind::kShiftRightLogical {
            return optional_V_Word::new();
        }
        let x = ShiftOp::left_Word(high);
        if ShiftOp::left_Word(low).base.op_ne(x.base) {
            return optional_V_Word::new();
        }
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(ShiftOp::right(high)),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(ShiftOp::right(low)),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) && k1.wrapping_add(k2) == rep.base.base.bit_width() as usize
            && k1 >= 0
            && k2 >= 0
        {
            if k1 == 0 || k2 == 0 {
                if kind == word_binop_op_kind::kBitwiseXor {
                    return optional_V_Word::new_V_Word_0(AssemblerOpInterface_d6e9::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        0,
                        rep,
                    ));
                } else {
                    return optional_V_Word::new_V_Word_0(x);
                }
            }
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_d6e9::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)),
                rep,
            ));
        }
        if kind == word_binop_op_kind::kBitwiseXor {
            // Can't guarantee that rotation amount is not 0.
            return optional_V_Word::new();
        }
        let mut a = V_Word::new();
        let mut b = V_Word::new();
        let mut k: usize = 0;
        if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V_Any::new_Word32(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_d6e9::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(b)),
                rep,
            ));
        } else if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V_Any::new_Word32(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_d6e9::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)),
                rep,
            ));
        }
        optional_V_Word::new()
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryReduceToRor(
        this: *mut Self,
        left: V_Word,
        right: V_Word,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
    ) -> optional_V_Word {
        if !turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
            kind,
            turboshaft_any_of_Kind_Kind_bdbcf::new(&word_binop_op_kind::kBitwiseOr, &word_binop_op_kind::kBitwiseXor),
        ) {
            return optional_V_Word::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::TryReduceRorInTree(this, left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_Word(left));
        if high.is_null() {
            return optional_V_Word::new();
        }
        let mut low: *const ShiftOp = (*(*this).matcher_).TryCast_ShiftOp(V_AnyOrNone::new_Word(right));
        if low.is_null() {
            return optional_V_Word::new();
        }
        if (*low).kind == shift_op_kind::kShiftLeft {
            swap_const_ShiftOp_ptr(&raw mut low, &raw mut high);
        }
        if (*high).kind != shift_op_kind::kShiftLeft || (*low).kind != shift_op_kind::kShiftRightLogical {
            return optional_V_Word::new();
        }
        let x = ShiftOp::left_Word(high);
        if ShiftOp::left_Word(low).base.op_ne(x.base) {
            return optional_V_Word::new();
        }
        let mut k1: usize = 0;
        let mut k2: usize = 0;
        if (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(ShiftOp::right(high)),
            rep,
            &raw mut k1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(ShiftOp::right(low)),
            rep,
            &raw mut k2,
            std::ptr::null_mut::<isize>(),
        ) && k1.wrapping_add(k2) == rep.base.base.bit_width() as usize
            && k1 >= 0
            && k2 >= 0
        {
            if k1 == 0 || k2 == 0 {
                if kind == word_binop_op_kind::kBitwiseXor {
                    return optional_V_Word::new_V_Word_0(AssemblerOpInterface_af8c::WordConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        0,
                        rep,
                    ));
                } else {
                    return optional_V_Word::new_V_Word_0(x);
                }
            }
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_af8c::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)),
                rep,
            ));
        }
        if kind == word_binop_op_kind::kBitwiseXor {
            // Can't guarantee that rotation amount is not 0.
            return optional_V_Word::new();
        }
        let mut a = V_Word::new();
        let mut b = V_Word::new();
        let mut k: usize = 0;
        if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V_Any::new_Word32(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_af8c::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Word(b)),
                rep,
            ));
        } else if OperationMatcher::MatchWordSub_Word(
            (*this).matcher_,
            V_Any::new_Word32(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.op_eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional_V_Word::new_V_Word_0(AssemblerOpInterface_af8c::RotateRight(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                x,
                ConstOrV_Word32_u32::new_Word32(ShiftOp::right(low)),
                rep,
            ));
        }
        optional_V_Word::new()
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: OverflowCheckedBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Tuple_Word_Word32 {
        if ShouldSkipOptimizationStep() {
            return V_Tuple_Word_Word32::new_OpIndex(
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
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
        {
            return Self::ReduceOverflowCheckedBinop(this, right, left, kind, rep);
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // constant folding
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            let mut k1: i32 = 0;
            let mut k2: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut k2)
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
                return V_Tuple_Word_Word32::new_Word32Pair(AssemblerOpInterface_d6e9::MakeTuple_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        res,
                    ),
                    AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        overflow as i32,
                    ),
                ));
            }
        } else {
            let mut k1: isize = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchIntegralWord64Constant(V_Any::new_Word(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord64Constant(V_Any::new_Word(right), &raw mut k2)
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
                return V_Tuple_Word_Word32::new_Tuple_Word64_Word32(
                    AssemblerOpInterface_d6e9::MakeTuple_Word64_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_d6e9::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            res,
                        ),
                        AssemblerOpInterface_d6e9::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_07a1d(
            kind,
            turboshaft_any_of_Kind_Kind_2ebf2::new(
                &overflow_checked_binop_op_kind::kSignedAdd,
                &overflow_checked_binop_op_kind::kSignedSub,
            ),
        ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(right))
        {
            return AssemblerOpInterface_d6e9::MakeTuple_Word_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                left,
                AssemblerOpInterface_d6e9::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    0,
                ),
            );
        }
        if kind == overflow_checked_binop_op_kind::kSignedMul {
            let mut k: isize = 0;
            if (*(*this).matcher_).MatchIntegralWordConstant(V_Any::new_Word(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface_d6e9::MakeTuple_Word_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            0,
                            rep,
                        ),
                        AssemblerOpInterface_d6e9::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            false as i32,
                        ),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface_d6e9::MakeTuple_Word_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_d6e9::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            false as i32,
                        ),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface_d6e9::IntSubCheckOverflow(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            0,
                            rep,
                        ),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface_d6e9::IntAddCheckOverflow(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        left,
                        left,
                        rep,
                    );
                }
            }
        }
        if kind == overflow_checked_binop_op_kind::kSignedAdd && left.base.op_eq(right.base) {
            let mut amount: u16 = 0;
            // UntagSmi(x) + UntagSmi(x)  =>  (x, false)
            // (where UntagSmi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V_Word32::new();
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word32(
                V_Any::new_Word(left),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V_Tuple_Word_Word32::new_Word32Pair(AssemblerOpInterface_d6e9::MakeTuple_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    x,
                    AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
            let mut t1 = V_Word32::new();
            let mut tk = V_Word32::new();
            if OperationMatcher::MatchWordBinop_Word32(
                (*this).matcher_,
                V_Any::new_Word(left),
                ValueMatch_Word32_1::new_V_Word32_ptr(&raw mut t1),
                ValueMatch_Word32_1::new_V_Word32_ptr(&raw mut tk),
                detail_OptionMatch_Kind_e2e4c::new_Kind_ptr(&raw mut bitwise_op_kind),
                OptionMatch_WordRepresentation::new_WordRepresentation_ref(WordRepresentation::Word32()),
            ) {
                let mut x = V_Word32::new();
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word32(
                    V_Any::new_Word32(t1),
                    &raw mut x,
                    WordRepresentation::Word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(tk), &raw mut k) {
                        match bitwise_op_kind {
                            word_binop_op_kind::kBitwiseAnd
                            | word_binop_op_kind::kBitwiseOr
                            | word_binop_op_kind::kBitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface_d6e9::MakeTuple_Word_Word32(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_e067
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        AssemblerOpInterface_d6e9::WordBinop(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_e067
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            V_Word::new_Word32(x),
                                            V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_e067
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                k << 1,
                                            )),
                                            bitwise_op_kind,
                                            WordRepresentation::Word32(),
                                        ),
                                        AssemblerOpInterface_d6e9::Word32Constant(
                                            &raw mut (*Self::Asm(this))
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
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V_Tuple_Word_Word32::new_OpIndex(UniformReducerAdapter_cbd2::ReduceOverflowCheckedBinop_V_Word_V_Word_1500(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop(
        this: *mut Self,
        mut left: V_Word,
        mut right: V_Word,
        kind: OverflowCheckedBinopOp_Kind,
        rep: WordRepresentation,
    ) -> V_Tuple_Word_Word32 {
        if ShouldSkipOptimizationStep() {
            return V_Tuple_Word_Word32::new_OpIndex(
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
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Word(right))
        {
            return Self::ReduceOverflowCheckedBinop(this, right, left, kind, rep);
        }
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            left = Self::TryRemoveWord32ToWord64Conversion(this, left);
            right = Self::TryRemoveWord32ToWord64Conversion(this, right);
        }
        // constant folding
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            let mut k1: i32 = 0;
            let mut k2: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word(right), &raw mut k2)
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
                return V_Tuple_Word_Word32::new_Word32Pair(AssemblerOpInterface_af8c::MakeTuple_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        res,
                    ),
                    AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        overflow as i32,
                    ),
                ));
            }
        } else {
            let mut k1: isize = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchIntegralWord64Constant(V_Any::new_Word(left), &raw mut k1)
                && (*(*this).matcher_).MatchIntegralWord64Constant(V_Any::new_Word(right), &raw mut k2)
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
                return V_Tuple_Word_Word32::new_Tuple_Word64_Word32(
                    AssemblerOpInterface_af8c::MakeTuple_Word64_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        AssemblerOpInterface_af8c::Word64Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            res,
                        ),
                        AssemblerOpInterface_af8c::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_07a1d(
            kind,
            turboshaft_any_of_Kind_Kind_2ebf2::new(
                &overflow_checked_binop_op_kind::kSignedAdd,
                &overflow_checked_binop_op_kind::kSignedSub,
            ),
        ) && (*(*this).matcher_).MatchZero(V_Any::new_Word(right))
        {
            return AssemblerOpInterface_af8c::MakeTuple_Word_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                left,
                AssemblerOpInterface_af8c::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    0,
                ),
            );
        }
        if kind == overflow_checked_binop_op_kind::kSignedMul {
            let mut k: isize = 0;
            if (*(*this).matcher_).MatchIntegralWordConstant(V_Any::new_Word(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface_af8c::MakeTuple_Word_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            0,
                            rep,
                        ),
                        AssemblerOpInterface_af8c::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            false as i32,
                        ),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface_af8c::MakeTuple_Word_Word32(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        left,
                        AssemblerOpInterface_af8c::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            false as i32,
                        ),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface_af8c::IntSubCheckOverflow(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            0,
                            rep,
                        ),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface_af8c::IntAddCheckOverflow(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        left,
                        left,
                        rep,
                    );
                }
            }
        }
        if kind == overflow_checked_binop_op_kind::kSignedAdd && left.base.op_eq(right.base) {
            let mut amount: u16 = 0;
            // UntagSmi(x) + UntagSmi(x)  =>  (x, false)
            // (where UntagSmi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V_Word32::new();
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word32(
                V_Any::new_Word(left),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V_Tuple_Word_Word32::new_Word32Pair(AssemblerOpInterface_af8c::MakeTuple_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    x,
                    AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
            let mut t1 = V_Word32::new();
            let mut tk = V_Word32::new();
            if OperationMatcher::MatchWordBinop_Word32(
                (*this).matcher_,
                V_Any::new_Word(left),
                ValueMatch_Word32_1::new_V_Word32_ptr(&raw mut t1),
                ValueMatch_Word32_1::new_V_Word32_ptr(&raw mut tk),
                detail_OptionMatch_Kind_e2e4c::new_Kind_ptr(&raw mut bitwise_op_kind),
                OptionMatch_WordRepresentation::new_WordRepresentation_ref(WordRepresentation::Word32()),
            ) {
                let mut x = V_Word32::new();
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word32(
                    V_Any::new_Word32(t1),
                    &raw mut x,
                    WordRepresentation::Word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(tk), &raw mut k) {
                        match bitwise_op_kind {
                            word_binop_op_kind::kBitwiseAnd
                            | word_binop_op_kind::kBitwiseOr
                            | word_binop_op_kind::kBitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface_af8c::MakeTuple_Word_Word32(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        AssemblerOpInterface_af8c::WordBinop(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            V_Word::new_Word32(x),
                                            V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                                                &raw mut (*Self::Asm(this))
                                                    .base_GraphVisitor_161e
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                k << 1,
                                            )),
                                            bitwise_op_kind,
                                            WordRepresentation::Word32(),
                                        ),
                                        AssemblerOpInterface_af8c::Word32Constant(
                                            &raw mut (*Self::Asm(this))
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
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V_Tuple_Word_Word32::new_OpIndex(UniformReducerAdapter_8c77::ReduceOverflowCheckedBinop_V_Word_V_Word_efc3(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    // Checks if {al, ah} is the result of an add128(x, 0, y, 0) and {bh} is
    // another constant 0 high half, and returns the nested add128 if so.
    // Returns nullptr if it fails to match the pattern.
    #[inline]
    pub unsafe fn TryMatchAdd3(
        this: *mut Self,
        al: V_Word64,
        ah: V_Word64,
        bh: V_Word64,
    ) -> *const Word64AddSub128BinopOp {
        let p0: *const ProjectionOp = (*(*this).matcher_).TryCast_ProjectionOp(V_AnyOrNone::new_Word64(al));
        if p0.is_null() || (*p0).index != 0 {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        let p1: *const ProjectionOp = (*(*this).matcher_).TryCast_ProjectionOp(V_AnyOrNone::new_Word64(ah));
        if p1.is_null() || (*p1).index != 1 {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if ProjectionOp::input(p0).base.op_ne(ProjectionOp::input(p1).base) {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if !(*(*(*this).matcher_).Get(V_AnyOrNone::new_Word64(al))).saturated_use_count.Is(0)
            || !(*(*(*this).matcher_).Get(V_AnyOrNone::new_Word64(ah))).saturated_use_count.Is(0)
        {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        let nested: *const Word64AddSub128BinopOp =
            (*(*this).matcher_).TryCast_Word64AddSub128BinopOp(V_AnyOrNone::new_Any(ProjectionOp::input(p0)));
        if nested.is_null() {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if (*nested).kind != word64_add_sub128_binop_op_kind::kAdd {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if !(*(*this).matcher_).MatchZero(V_Any::new_Word64(Word64AddSub128BinopOp::left_high(nested)))
            || !(*(*this).matcher_).MatchZero(V_Any::new_Word64(Word64AddSub128BinopOp::right_high(nested)))
            || !(*(*this).matcher_).MatchZero(V_Any::new_Word64(bh))
        {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        nested
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryMatchAdd3(
        this: *mut Self,
        al: V_Word64,
        ah: V_Word64,
        bh: V_Word64,
    ) -> *const Word64AddSub128BinopOp {
        let p0: *const ProjectionOp = (*(*this).matcher_).TryCast_ProjectionOp(V_AnyOrNone::new_Word64(al));
        if p0.is_null() || (*p0).index != 0 {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        let p1: *const ProjectionOp = (*(*this).matcher_).TryCast_ProjectionOp(V_AnyOrNone::new_Word64(ah));
        if p1.is_null() || (*p1).index != 1 {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if ProjectionOp::input(p0).base.op_ne(ProjectionOp::input(p1).base) {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if !(*(*(*this).matcher_).Get(V_AnyOrNone::new_Word64(al))).saturated_use_count.Is(0)
            || !(*(*(*this).matcher_).Get(V_AnyOrNone::new_Word64(ah))).saturated_use_count.Is(0)
        {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        let nested: *const Word64AddSub128BinopOp =
            (*(*this).matcher_).TryCast_Word64AddSub128BinopOp(V_AnyOrNone::new_Any(ProjectionOp::input(p0)));
        if nested.is_null() {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if (*nested).kind != word64_add_sub128_binop_op_kind::kAdd {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        if !(*(*this).matcher_).MatchZero(V_Any::new_Word64(Word64AddSub128BinopOp::left_high(nested)))
            || !(*(*this).matcher_).MatchZero(V_Any::new_Word64(Word64AddSub128BinopOp::right_high(nested)))
            || !(*(*this).matcher_).MatchZero(V_Any::new_Word64(bh))
        {
            return std::ptr::null::<Word64AddSub128BinopOp>();
        }
        nested
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceWord64AddSub128Binop(
        this: *mut Self,
        al: V_Word64,
        ah: V_Word64,
        bl: V_Word64,
        bh: V_Word64,
        kind: Word64AddSub128BinopOp_Kind,
    ) -> V_Word64Pair {
        if ShouldSkipOptimizationStep() {
            return V_Word64Pair::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWord64AddSub128Binop_V_Word64_dd86(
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
                return AssemblerOpInterface_d6e9::Word64Add3(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface_d6e9::Word64Add3(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // defined(V8_TARGET_ARCH_LOONG64) || defined(V8_TARGET_ARCH_MIPS64) ||
        // defined(V8_TARGET_ARCH_RISCV64)
        V_Word64Pair::new_OpIndex(UniformReducerAdapter_cbd2::ReduceWord64AddSub128Binop_V_Word64_dd86(
            this as *mut UniformReducerAdapter_cbd2,
            al,
            ah,
            bl,
            bh,
            kind,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceWord64AddSub128Binop(
        this: *mut Self,
        al: V_Word64,
        ah: V_Word64,
        bl: V_Word64,
        bh: V_Word64,
        kind: Word64AddSub128BinopOp_Kind,
    ) -> V_Word64Pair {
        if ShouldSkipOptimizationStep() {
            return V_Word64Pair::new_OpIndex(UniformReducerAdapter_8c77::ReduceWord64AddSub128Binop_V_Word64_eaa6(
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
                return AssemblerOpInterface_af8c::Word64Add3(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::TryMatchAdd3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface_af8c::Word64Add3(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // defined(V8_TARGET_ARCH_LOONG64) || defined(V8_TARGET_ARCH_MIPS64) ||
        // defined(V8_TARGET_ARCH_RISCV64)
        V_Word64Pair::new_OpIndex(UniformReducerAdapter_8c77::ReduceWord64AddSub128Binop_V_Word64_eaa6(
            this as *mut UniformReducerAdapter_8c77,
            al,
            ah,
            bl,
            bh,
            kind,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceComparison(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if ShouldSkipOptimizationStep() {
            return V_Word32::new_OpIndex(UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
                this as *mut UniformReducerAdapter_cbd2,
                left,
                right,
                kind,
                rep,
            ));
        }
        if kind == comparison_op_kind::kEqual {
            return Self::ReduceCompareEqual(this, left, right, rep);
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(left)));
            right = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(right)));
        }
        if left.base.op_eq(right.base)
            && !op_eq_62f8(
                rep,
                any_of_beef::new(&RegisterRepresentation::Float32(), &RegisterRepresentation::Float64()),
            )
            && turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_cea17(
                kind,
                turboshaft_any_of_Kind_Kind_Kind_Kind_d330f::new(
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
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        1,
                    );
                }
                comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kSignedLessThan => {
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        0,
                    );
                }
                _ => {}
            }
        }
        // constant folding
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right))
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left))
        {
            match rep.value() {
                0 | 1 => {
                    if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_a225e(
                        kind,
                        turboshaft_any_of_Kind_Kind_3a4e8::new(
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
                                comparison_op_kind::kSignedLessThan => {
                                    return AssemblerOpInterface_d6e9::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                    );
                                }
                                comparison_op_kind::kSignedLessThanOrEqual => {
                                    return AssemblerOpInterface_d6e9::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                    );
                                }
                                comparison_op_kind::kEqual
                                | comparison_op_kind::kUnsignedLessThan
                                | comparison_op_kind::kUnsignedLessThanOrEqual => {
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
                                comparison_op_kind::kUnsignedLessThan => {
                                    return AssemblerOpInterface_d6e9::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                    );
                                }
                                comparison_op_kind::kUnsignedLessThanOrEqual => {
                                    return AssemblerOpInterface_d6e9::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                    );
                                }
                                comparison_op_kind::kEqual
                                | comparison_op_kind::kSignedLessThan
                                | comparison_op_kind::kSignedLessThanOrEqual => {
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
                            comparison_op_kind::kSignedLessThan => {
                                return AssemblerOpInterface_d6e9::Word32Constant(
                                    &raw mut (*Self::Asm(this))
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
                                );
                            }
                            comparison_op_kind::kSignedLessThanOrEqual => {
                                return AssemblerOpInterface_d6e9::Word32Constant(
                                    &raw mut (*Self::Asm(this))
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
                                );
                            }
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
                            comparison_op_kind::kSignedLessThan => {
                                return AssemblerOpInterface_d6e9::Word32Constant(
                                    &raw mut (*Self::Asm(this))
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
                                );
                            }
                            comparison_op_kind::kSignedLessThanOrEqual => {
                                return AssemblerOpInterface_d6e9::Word32Constant(
                                    &raw mut (*Self::Asm(this))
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
                                );
                            }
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
            return AssemblerOpInterface_d6e9::Comparison(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                Self::UndoFloat32ToFloat64Conversion(this, V_Float64::Cast_Any(left)).base,
                Self::UndoFloat32ToFloat64Conversion(this, V_Float64::Cast_Any(right)).base,
                kind,
                RegisterRepresentation::Float32(),
            );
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
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_d6e9::Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        left,
                        V_Any::new_Word(AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            0,
                            rep_w,
                        )),
                        rep_w.base,
                    );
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
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_d6e9::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V_Word::new();
            let mut y = V_Word::new();
            let mut k1: u16 = 0;
            let mut k2: u16 = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                right,
                &raw mut y,
                rep_w,
                &raw mut k2,
            ) && k1 == k2
            {
                return AssemblerOpInterface_d6e9::Comparison(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    x.base,
                    y.base,
                    kind,
                    rep_w.base,
                );
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V_Word::new();
            let mut k1: u16 = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(left))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface_d6e9::Comparison(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        x.base,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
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
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                right,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(left, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(right))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface_d6e9::Comparison(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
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
            if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                let mut left_sign_extended = optional_bool::new();
                let mut right_sign_extended = optional_bool::new();
                if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                    && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                {
                    if op_ne_bool_bool_0(&raw const left_sign_extended, &true)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let SetSigned = MachineOptimizationReducer_c419_ReduceComparison_Lambda { _empty: 0 };
                        return AssemblerOpInterface_d6e9::Comparison(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(left))).base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(right)))
                                .base,
                            MachineOptimizationReducer_c419_ReduceComparison_Lambda::call(
                                &raw const SetSigned,
                                kind,
                                false,
                            ),
                            WordRepresentation::Word32().base,
                        );
                    } else if op_ne_bool_bool_0(&raw const left_sign_extended, &false)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface_d6e9::Comparison(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(left))).base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(right)))
                                .base,
                            kind,
                            WordRepresentation::Word32().base,
                        );
                    }
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceComparison(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        kind: ComparisonOp_Kind,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if ShouldSkipOptimizationStep() {
            return V_Word32::new_OpIndex(UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
                this as *mut UniformReducerAdapter_8c77,
                left,
                right,
                kind,
                rep,
            ));
        }
        if kind == comparison_op_kind::kEqual {
            return Self::ReduceCompareEqual(this, left, right, rep);
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(left)));
            right = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(right)));
        }
        if left.base.op_eq(right.base)
            && !op_eq_62f8(
                rep,
                any_of_beef::new(&RegisterRepresentation::Float32(), &RegisterRepresentation::Float64()),
            )
            && turboshaft_op_eq_Kind_Kind_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_Kind_Kind_40_cea17(
                kind,
                turboshaft_any_of_Kind_Kind_Kind_Kind_d330f::new(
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
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        1,
                    );
                }
                comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kSignedLessThan => {
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        0,
                    );
                }
                _ => {}
            }
        }
        // constant folding
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right))
            && (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left))
        {
            match rep.value() {
                0 | 1 => {
                    if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_a225e(
                        kind,
                        turboshaft_any_of_Kind_Kind_3a4e8::new(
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
                                comparison_op_kind::kSignedLessThan => {
                                    return AssemblerOpInterface_af8c::Word32Constant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (k1 < k2) as i32,
                                    );
                                }
                                comparison_op_kind::kSignedLessThanOrEqual => {
                                    return AssemblerOpInterface_af8c::Word32Constant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (k1 <= k2) as i32,
                                    );
                                }
                                comparison_op_kind::kEqual
                                | comparison_op_kind::kUnsignedLessThan
                                | comparison_op_kind::kUnsignedLessThanOrEqual => {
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
                                comparison_op_kind::kUnsignedLessThan => {
                                    return AssemblerOpInterface_af8c::Word32Constant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (k1 < k2) as i32,
                                    );
                                }
                                comparison_op_kind::kUnsignedLessThanOrEqual => {
                                    return AssemblerOpInterface_af8c::Word32Constant(
                                        &raw mut (*Self::Asm(this))
                                            .base_GraphVisitor_161e
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        (k1 <= k2) as i32,
                                    );
                                }
                                comparison_op_kind::kEqual
                                | comparison_op_kind::kSignedLessThan
                                | comparison_op_kind::kSignedLessThanOrEqual => {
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
                            comparison_op_kind::kSignedLessThan => {
                                return AssemblerOpInterface_af8c::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    (k1 < k2) as i32,
                                );
                            }
                            comparison_op_kind::kSignedLessThanOrEqual => {
                                return AssemblerOpInterface_af8c::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    (k1 <= k2) as i32,
                                );
                            }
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
                            comparison_op_kind::kSignedLessThan => {
                                return AssemblerOpInterface_af8c::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    (k1 < k2) as i32,
                                );
                            }
                            comparison_op_kind::kSignedLessThanOrEqual => {
                                return AssemblerOpInterface_af8c::Word32Constant(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    (k1 <= k2) as i32,
                                );
                            }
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
            return AssemblerOpInterface_af8c::Comparison(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                Self::UndoFloat32ToFloat64Conversion(this, V_Float64::Cast_Any(left)).base,
                Self::UndoFloat32ToFloat64Conversion(this, V_Float64::Cast_Any(right)).base,
                kind,
                RegisterRepresentation::Float32(),
            );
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
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_af8c::Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        left,
                        V_Any::new_Word(AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            0,
                            rep_w,
                        )),
                        rep_w.base,
                    );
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
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                    return AssemblerOpInterface_af8c::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V_Word::new();
            let mut y = V_Word::new();
            let mut k1: u16 = 0;
            let mut k2: u16 = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                right,
                &raw mut y,
                rep_w,
                &raw mut k2,
            ) && k1 == k2
            {
                return AssemblerOpInterface_af8c::Comparison(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    x.base,
                    y.base,
                    kind,
                    rep_w.base,
                );
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V_Word::new();
            let mut k1: u16 = 0;
            let mut k2: isize = 0;
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                left,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(left))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface_af8c::Comparison(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        x.base,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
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
            if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                right,
                &raw mut x,
                rep_w,
                &raw mut k1,
            ) && (*(*this).matcher_).MatchIntegralWordConstant(left, rep_w, &raw mut k2)
                && Self::CountLeadingSignBits(k2, rep_w) > k1
            {
                if (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(right))).saturated_use_count.Is(0) {
                    return AssemblerOpInterface_af8c::Comparison(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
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
            if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                let mut left_sign_extended = optional_bool::new();
                let mut right_sign_extended = optional_bool::new();
                if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                    && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                {
                    if op_ne_bool_bool_0(&raw const left_sign_extended, &true)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let SetSigned = MachineOptimizationReducer_9b84_ReduceComparison_Lambda { _empty: 0 };
                        return AssemblerOpInterface_af8c::Comparison(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(left))).base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(right)))
                                .base,
                            MachineOptimizationReducer_9b84_ReduceComparison_Lambda::call(
                                &raw const SetSigned,
                                kind,
                                false,
                            ),
                            WordRepresentation::Word32().base,
                        );
                    } else if op_ne_bool_bool_0(&raw const left_sign_extended, &false)
                        && op_ne_bool_bool_0(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface_af8c::Comparison(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(left))).base,
                            Self::UndoWord32ToWord64Conversion(this, V_Word::new_Word64(V_Word64::Cast_Any(right)))
                                .base,
                            kind,
                            WordRepresentation::Word32().base,
                        );
                    }
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_9b84_ReduceComparison_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_c419_ReduceComparison_Lambda {
    pub _empty: u8,
}

impl MachineOptimizationReducer_c419_ReduceComparison_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ComparisonOp_Kind, is_signed: bool) -> ComparisonOp_Kind {
        match kind {
            comparison_op_kind::kSignedLessThan | comparison_op_kind::kUnsignedLessThan => {
                return if is_signed {
                    comparison_op_kind::kSignedLessThan
                } else {
                    comparison_op_kind::kUnsignedLessThan
                };
            }
            comparison_op_kind::kSignedLessThanOrEqual | comparison_op_kind::kUnsignedLessThanOrEqual => {
                return if is_signed {
                    comparison_op_kind::kSignedLessThanOrEqual
                } else {
                    comparison_op_kind::kUnsignedLessThanOrEqual
                };
            }
            comparison_op_kind::kEqual => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MachineOptimizationReducer_9b84_ReduceComparison_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ComparisonOp_Kind, is_signed: bool) -> ComparisonOp_Kind {
        match kind {
            comparison_op_kind::kSignedLessThan | comparison_op_kind::kUnsignedLessThan => {
                return if is_signed {
                    comparison_op_kind::kSignedLessThan
                } else {
                    comparison_op_kind::kUnsignedLessThan
                };
            }
            comparison_op_kind::kSignedLessThanOrEqual | comparison_op_kind::kUnsignedLessThanOrEqual => {
                return if is_signed {
                    comparison_op_kind::kSignedLessThanOrEqual
                } else {
                    comparison_op_kind::kUnsignedLessThanOrEqual
                };
            }
            comparison_op_kind::kEqual => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceShift(
        this: *mut Self,
        mut left: V_Word,
        right: V_Word32,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceShift_V_Word_V_Word32_d3b5(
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
            V_Any::new_Word(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(right), &raw mut amount) {
                amount = amount & (rep.base.base.bit_width() as i32).wrapping_sub(1) as u32;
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
                                        AssemblerOpInterface_d6e9::Unreachable(
                                            &raw mut (*Self::Asm(this))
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
                                        return V_Word::Invalid();
                                    }
                                }
                                match rep.value() {
                                    0 => {
                                        return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_e067
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            (c_signed as i32).wrapping_shr(amount),
                                        ));
                                    }
                                    1 => {
                                        return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_e067
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            c_signed.wrapping_shr(amount),
                                        ));
                                    }
                                    _ => {}
                                }
                            }
                            match rep.value() {
                                0 => {
                                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                                        &raw mut (*Self::Asm(this))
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
                                    return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                                        &raw mut (*Self::Asm(this))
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
                        return AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    shift_op_kind::kRotateRight | shift_op_kind::kRotateLeft => {
                        if kind == shift_op_kind::kRotateRight {
                            match rep.value() {
                                0 => {
                                    return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                                        &raw mut (*Self::Asm(this))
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
                                    return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                                        &raw mut (*Self::Asm(this))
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
                                return V_Word::new_Word32(AssemblerOpInterface_d6e9::Word32Constant_u32(
                                    &raw mut (*Self::Asm(this))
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
                                return V_Word::new_Word64(AssemblerOpInterface_d6e9::Word64Constant_usize(
                                    &raw mut (*Self::Asm(this))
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
        if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(right), &raw mut amount)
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
                let mut x = V_Word::new();
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V_Any::new_Word(left),
                    &raw mut x,
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface_d6e9::ShiftRightArithmeticShiftOutZeros(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return AssemblerOpInterface_d6e9::ShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher_).MatchConstantRightShift_Word(V_Any::new_Word(left), &raw mut x, rep, &raw mut k)
                    && k == amount
                {
                    return AssemblerOpInterface_d6e9::WordBitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        x,
                        AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            rep.MaxUnsignedValue().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_eff3f(
                kind,
                turboshaft_any_of_Kind_Kind_f8d86::new(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V_Word::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V_Any::new_Word(left),
                    &raw mut x,
                    shift_op_kind::kShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == (rep.base.base.bit_width() as i32).wrapping_sub(1) && Self::IsBit(this, x) {
                        return AssemblerOpInterface_d6e9::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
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
                                rep,
                            ),
                            x,
                            rep,
                        );
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= (rep.base.base.bit_width() as i32).wrapping_sub(8) && Self::IsInt8(this, x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= (rep.base.base.bit_width() as i32).wrapping_sub(16) && Self::IsInt16(this, x) {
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
                any_of_Kind_Kind_Kind::new(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    &shift_op_kind::kShiftRightLogical,
                ),
            ) {
                let mut x = V_Word::new();
                let mut inner_kind: ShiftOp_Kind = 0;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
                    V_Any::new_Word(left),
                    &raw mut x,
                    &raw mut inner_kind,
                    &raw mut inner_rep,
                    &raw mut inner_amount,
                ) && op_eq_MaybeRegisterRepresentation(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.base.base.bit_width() as i32
                {
                    let inner_is_arith: bool = inner_kind == shift_op_kind::kShiftRightArithmetic
                        || inner_kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    let outer_is_arith: bool = kind == shift_op_kind::kShiftRightArithmetic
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
                        return AssemblerOpInterface_d6e9::Shift(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if inner_kind == shift_op_kind::kShiftRightLogical && kind == shift_op_kind::kShiftRightLogical {
                        return AssemblerOpInterface_d6e9::Shift(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32),
                            shift_op_kind::kShiftRightLogical,
                            rep,
                        );
                    }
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
            let mut amount = V_Word32::new();
            let mut mask: usize = 0;
            if OperationMatcher::MatchBitwiseAndWithConstant_Word32(
                (*this).matcher_,
                V_Any::new_Word32(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::Word32(),
            ) && (mask & kShiftMask) == kShiftMask
            {
                return AssemblerOpInterface_d6e9::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    left,
                    ConstOrV_Word32_u32::new_Word32(amount),
                    kind,
                    rep,
                );
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_cbd2::ReduceShift_V_Word_V_Word32_d3b5(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceShift(
        this: *mut Self,
        mut left: V_Word,
        right: V_Word32,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
    ) -> V_Word {
        if ShouldSkipOptimizationStep() {
            return V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceShift_V_Word_V_Word32_0e14(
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
            V_Any::new_Word(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(right), &raw mut amount) {
                amount = amount & (rep.base.base.bit_width() as i32).wrapping_sub(1) as u32;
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
                                        AssemblerOpInterface_af8c::Unreachable(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                        );
                                        return V_Word::Invalid();
                                    }
                                }
                                match rep.value() {
                                    0 => {
                                        return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            (c_signed as i32).wrapping_shr(amount),
                                        ));
                                    }
                                    1 => {
                                        return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant(
                                            &raw mut (*Self::Asm(this))
                                                .base_GraphVisitor_161e
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            c_signed.wrapping_shr(amount),
                                        ));
                                    }
                                    _ => {}
                                }
                            }
                            match rep.value() {
                                0 => {
                                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                                        &raw mut (*Self::Asm(this))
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
                                    return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                                        &raw mut (*Self::Asm(this))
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
                        return AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    shift_op_kind::kRotateRight | shift_op_kind::kRotateLeft => {
                        if kind == shift_op_kind::kRotateRight {
                            match rep.value() {
                                0 => {
                                    return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                                        &raw mut (*Self::Asm(this))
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
                                    return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                                        &raw mut (*Self::Asm(this))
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
                                return V_Word::new_Word32(AssemblerOpInterface_af8c::Word32Constant_u32(
                                    &raw mut (*Self::Asm(this))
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
                                return V_Word::new_Word64(AssemblerOpInterface_af8c::Word64Constant_usize(
                                    &raw mut (*Self::Asm(this))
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
        if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(right), &raw mut amount)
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
                let mut x = V_Word::new();
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V_Any::new_Word(left),
                    &raw mut x,
                    shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface_af8c::ShiftRightArithmeticShiftOutZeros(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return AssemblerOpInterface_af8c::ShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher_).MatchConstantRightShift_Word(V_Any::new_Word(left), &raw mut x, rep, &raw mut k)
                    && k == amount
                {
                    return AssemblerOpInterface_af8c::WordBitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        x,
                        AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            rep.MaxUnsignedValue().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_eff3f(
                kind,
                turboshaft_any_of_Kind_Kind_f8d86::new(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V_Word::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher_).MatchConstantShift_Word(
                    V_Any::new_Word(left),
                    &raw mut x,
                    shift_op_kind::kShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == (rep.base.base.bit_width() as i32).wrapping_sub(1) && Self::IsBit(this, x) {
                        return AssemblerOpInterface_af8c::WordSub(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                0,
                                rep,
                            ),
                            x,
                            rep,
                        );
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= (rep.base.base.bit_width() as i32).wrapping_sub(8) && Self::IsInt8(this, x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= (rep.base.base.bit_width() as i32).wrapping_sub(16) && Self::IsInt16(this, x) {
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
                any_of_Kind_Kind_Kind::new(
                    &shift_op_kind::kShiftRightArithmetic,
                    &shift_op_kind::kShiftRightArithmeticShiftOutZeros,
                    &shift_op_kind::kShiftRightLogical,
                ),
            ) {
                let mut x = V_Word::new();
                let mut inner_kind: ShiftOp_Kind = 0;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
                    V_Any::new_Word(left),
                    &raw mut x,
                    &raw mut inner_kind,
                    &raw mut inner_rep,
                    &raw mut inner_amount,
                ) && op_eq_MaybeRegisterRepresentation(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.base.base.bit_width() as i32
                {
                    let inner_is_arith: bool = inner_kind == shift_op_kind::kShiftRightArithmetic
                        || inner_kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    let outer_is_arith: bool = kind == shift_op_kind::kShiftRightArithmetic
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
                        return AssemblerOpInterface_af8c::Shift(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if inner_kind == shift_op_kind::kShiftRightLogical && kind == shift_op_kind::kShiftRightLogical {
                        return AssemblerOpInterface_af8c::Shift(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            ConstOrV_Word32_u32::new(inner_amount.wrapping_add(amount) as u32),
                            shift_op_kind::kShiftRightLogical,
                            rep,
                        );
                    }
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
            let mut amount = V_Word32::new();
            let mut mask: usize = 0;
            if OperationMatcher::MatchBitwiseAndWithConstant_Word32(
                (*this).matcher_,
                V_Any::new_Word32(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::Word32(),
            ) && (mask & kShiftMask) == kShiftMask
            {
                return AssemblerOpInterface_af8c::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    left,
                    ConstOrV_Word32_u32::new_Word32(amount),
                    kind,
                    rep,
                );
            }
        }
        V_Word::new_OpIndex(UniformReducerAdapter_8c77::ReduceShift_V_Word_V_Word32_0e14(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_OpIndex(condition));
            if decision.to_bool() {
                AssemblerOpInterface_d6e9::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) { if_true } else { if_false },
                );
                return V_None_::Invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated: bool = false;
            {
                let mut new_condition = rt::room!(optional_OpIndex);
                optional_OpIndex::ctor_V_Word32_0(
                    &raw mut new_condition,
                    &mut Self::ReduceBranchCondition(this, V_Word32::new_OpIndex(condition), &raw mut negated),
                );
                if new_condition.to_bool() {
                    if negated {
                        __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189(&raw mut if_true, &raw mut if_false);
                        hint = NegateBranchHint(hint);
                    }
                    return BranchEliminationReducer_6d30::ReduceBranch(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base,
                        V_Word32::new_OpIndex(*optional_OpIndex::value(&raw mut new_condition)),
                        if_true,
                        if_false,
                        hint,
                    );
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceBranch_OpIndex_f07d(
            this as *mut UniformReducerAdapter_cbd2,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceBranch(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_OpIndex(condition));
            if decision.to_bool() {
                AssemblerOpInterface_af8c::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) { if_true } else { if_false },
                );
                return V_None_::Invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated: bool = false;
            {
                let mut new_condition = rt::room!(optional_OpIndex);
                optional_OpIndex::ctor_V_Word32_0(
                    &raw mut new_condition,
                    &mut Self::ReduceBranchCondition(this, V_Word32::new_OpIndex(condition), &raw mut negated),
                );
                if new_condition.to_bool() {
                    if negated {
                        __Cr_swap_Block_ptr_Block_ptr_ref_Block_ptr_ref_41_13189(&raw mut if_true, &raw mut if_false);
                        hint = NegateBranchHint(hint);
                    }
                    return Self::ReduceBranch(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base,
                        *optional_OpIndex::value(&raw mut new_condition),
                        if_true,
                        if_false,
                        hint,
                    );
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceBranch_OpIndex_304a(
            this as *mut UniformReducerAdapter_8c77,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceDeoptimizeIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: V_EagerFrameState,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V_None_ {
        if ShouldSkipOptimizationStep() {
            return V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimizeIf_V_Word32_4734(
                this as *mut UniformReducerAdapter_cbd2,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
        if decision.to_bool() {
            if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) != negated {
                AssemblerOpInterface_d6e9::Deoptimize(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    frame_state,
                    parameters,
                );
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V_None_::Invalid();
        }
        let mut new_condition = Self::ReduceBranchCondition(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            BranchEliminationReducer_6d30::ReduceDeoptimizeIf(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base,
                *optional_V_Word32::value(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceDeoptimizeIf_V_Word32_4734(
                this as *mut UniformReducerAdapter_cbd2,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceDeoptimizeIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: V_EagerFrameState,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V_None_ {
        if ShouldSkipOptimizationStep() {
            return V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceDeoptimizeIf_V_Word32_90a7(
                this as *mut UniformReducerAdapter_8c77,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
        if decision.to_bool() {
            if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) != negated {
                AssemblerOpInterface_af8c::Deoptimize(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    frame_state,
                    parameters,
                );
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V_None_::Invalid();
        }
        let mut new_condition = Self::ReduceBranchCondition(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            Self::ReduceDeoptimizeIf(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base,
                *optional_V_Word32::value(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceDeoptimizeIf_V_Word32_90a7(
                this as *mut UniformReducerAdapter_8c77,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
            if decision.to_bool() {
                if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) != negated {
                    AssemblerOpInterface_d6e9::WasmTrap(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        frame_state,
                        trap_id,
                    );
                }
                // `TrapIf` doesn't produce a value.
                return V_None_::Invalid();
            }
            let mut new_condition = Self::ReduceBranchCondition(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return BranchEliminationReducer_6d30::ReduceTrapIf(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base,
                    *optional_V_Word32::value(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceTrapIf_V_Word32_0df8(
            this as *mut UniformReducerAdapter_cbd2,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceTrapIf(
        this: *mut Self,
        condition: V_Word32,
        frame_state: OptionalV_EagerFrameState,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
            if decision.to_bool() {
                if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) != negated {
                    AssemblerOpInterface_af8c::WasmTrap(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        frame_state,
                        trap_id,
                    );
                }
                // `TrapIf` doesn't produce a value.
                return V_None_::Invalid();
            }
            let mut new_condition = Self::ReduceBranchCondition(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return Self::ReduceTrapIf(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base,
                    *optional_V_Word32::value(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceTrapIf_V_Word32_24c9(
            this as *mut UniformReducerAdapter_8c77,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        mut vtrue: V_Any,
        mut vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(cond));
            if decision.to_bool() {
                return *if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) {
                    &raw mut vtrue
                } else {
                    &raw mut vfalse
                };
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_cbd2::ReduceSelect_V_Word32_V_Any_24a7(
            this as *mut UniformReducerAdapter_cbd2,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceSelect(
        this: *mut Self,
        cond: V_Word32,
        mut vtrue: V_Any,
        mut vfalse: V_Any,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOp_Implementation,
    ) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(cond));
            if decision.to_bool() {
                return *if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) {
                    &raw mut vtrue
                } else {
                    &raw mut vfalse
                };
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_8c77::ReduceSelect_V_Word32_V_Any_a86e(
            this as *mut UniformReducerAdapter_8c77,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceStaticAssert(this: *mut Self, condition: V_Word32, source: *const i8) -> V_None_ {
        'no_change: {
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
            if decision.to_bool() {
                if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V_None_::Invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceStaticAssert_V_Word32_const_i8_ptr(
            this as *mut UniformReducerAdapter_cbd2,
            condition,
            source,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceStaticAssert(this: *mut Self, condition: V_Word32, source: *const i8) -> V_None_ {
        'no_change: {
            let mut decision = Self::MatchBoolConstant(this, V_Any::new_Word32(condition));
            if decision.to_bool() {
                if *optional_bool::__Cr_op_deref_978b4(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V_None_::Invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceStaticAssert_V_Word32_const_i8_ptr(
            this as *mut UniformReducerAdapter_8c77,
            condition,
            source,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceSwitch(
        this: *mut Self,
        input: V_Word32,
        cases: Vector_Case,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(input), &raw mut value) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface_d6e9::Goto(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            (*if_value).destination,
                        );
                        return V_None_::new();
                    }
                }
                AssemblerOpInterface_d6e9::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    default_case,
                );
                return V_None_::new();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceSwitch_V_Word32_565f(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceSwitch(
        this: *mut Self,
        input: V_Word32,
        cases: Vector_Case,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(V_Any::new_Word32(input), &raw mut value) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface_af8c::Goto(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            (*if_value).destination,
                        );
                        return V_None_::new();
                    }
                }
                AssemblerOpInterface_af8c::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    default_case,
                );
                return V_None_::new();
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceSwitch_V_Word32_c093(
            this as *mut UniformReducerAdapter_8c77,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceStore(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if stored_rep.SizeInBytes() <= 4 {
                value = Self::TryRemoveWord32ToWord64Conversion(this, V_Word::new_OpIndex(value)).base;
            }
            index = OptionalOpIndex::new_OpIndex(Self::ReduceMemoryIndex(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_Enum() {
                1 | 0 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u8::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u16::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u32::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).Is_c22b(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base: *const WordBinopOp = (*(*this).matcher_).Cast_WordBinopOp(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                AssemblerOpInterface_d6e9::Store(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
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
                );
                return V_None_::Invalid();
            }
            return V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceStore_OpIndex_b496(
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
        V_None_::new_OpIndex(UniformReducerAdapter_cbd2::ReduceStore_OpIndex_b496(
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
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceStore(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if stored_rep.SizeInBytes() <= 4 {
                value = Self::TryRemoveWord32ToWord64Conversion(this, V_Word::new_OpIndex(value)).base;
            }
            index = OptionalOpIndex::new_OpIndex(Self::ReduceMemoryIndex(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_Enum() {
                1 | 0 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u8::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u16::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::ReduceWithTruncation(
                        this,
                        V_Word::new_OpIndex(value),
                        u32::MAX as usize,
                        WordRepresentation::Word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).Is_c22b(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base: *const WordBinopOp = (*(*this).matcher_).Cast_WordBinopOp(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                AssemblerOpInterface_af8c::Store(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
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
                );
                return V_None_::Invalid();
            }
            return V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceStore_OpIndex_77b6(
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
        V_None_::new_OpIndex(UniformReducerAdapter_8c77::ReduceStore_OpIndex_77b6(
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
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceLoad(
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
                index = OptionalOpIndex::new_OpIndex(Self::ReduceMemoryIndex(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base() && !index.base.valid() {
                    let mut left = V_Word64::new();
                    let mut right = V_Word64::new();
                    if OperationMatcher::MatchWordAdd_Word64(
                        (*this).matcher_,
                        V_Any::new_OpIndex(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::WordPtr(),
                    ) && Self::TryAdjustOffset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher_).Get(V_AnyOrNone::new_Word64(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base() && !kind.is_atomic() && !index.base.valid() {
                let base: *const ConstantOp =
                    (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_OpIndex(base_idx));
                if !base.is_null()
                    && turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674(
                        (*base).kind,
                        turboshaft_any_of_Kind_Kind_b47f9::new(
                            &constant_op_kind::kHeapObject,
                            &constant_op_kind::kCompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map_)
                        && op_eq_ab0f(
                            loaded_rep,
                            any_of_0832::new(
                                &MemoryRepresentation::TaggedPointer(),
                                &MemoryRepresentation::AnyTagged(),
                            ),
                        )
                    {
                        let pkind = PipelineData::pipeline_kind(Assembler_GraphVisitor_edd0::data(Self::Asm(this)));
                        if !(*this).broker.is_null() {
                            let mut scope = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut scope, (*this).broker, true);
                            let _scope = rt::guard(&raw mut scope);
                            let map = TryMakeRef_Map_Tagged_Map(
                                (*this).broker,
                                HeapObject::map(ConstantOp::handle(base).op_arrow().op_arrow()),
                                GetOrCreateDataFlags::new(),
                            );
                            if Self::MapLoadCanBeConstantFolded(this, map) {
                                return AssemblerOpInterface_d6e9::HeapConstant_Map(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    MapRef::object(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow())),
                                )
                                .base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String_, length_)
                        && op_eq(loaded_rep, MemoryRepresentation::Uint32())
                    {
                        let pkind = PipelineData::pipeline_kind(Assembler_GraphVisitor_edd0::data(Self::Asm(this)));
                        if !(*this).broker.is_null() {
                            let mut scope = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut scope, (*this).broker, true);
                            let _scope_2 = rt::guard(&raw mut scope);
                            let ref_ = TryMakeRef_HeapObject(
                                (*this).broker,
                                ConstantOp::handle(base),
                                GetOrCreateDataFlags::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::IsString(OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(
                                    &mut ref_.op_arrow(),
                                ) as *const ObjectRef)
                            {
                                return AssemblerOpInterface_d6e9::Word32Constant_u32(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_e067
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    StringRef::length(&ObjectRef::AsString(
                                        OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut ref_.op_arrow())
                                            as *const ObjectRef,
                                    )),
                                )
                                .base;
                            }
                        }
                    }
                }
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).Is_c22b(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base: *const WordBinopOp = (*(*this).matcher_).Cast_WordBinopOp(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface_d6e9::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    base_idx,
                    index,
                    kind,
                    loaded_rep,
                    result_rep,
                    offset,
                    element_scale,
                );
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
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceLoad(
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
                index = OptionalOpIndex::new_OpIndex(Self::ReduceMemoryIndex(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base() && !index.base.valid() {
                    let mut left = V_Word64::new();
                    let mut right = V_Word64::new();
                    if OperationMatcher::MatchWordAdd_Word64(
                        (*this).matcher_,
                        V_Any::new_OpIndex(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::WordPtr(),
                    ) && Self::TryAdjustOffset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher_).Get(V_AnyOrNone::new_Word64(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base() && !kind.is_atomic() && !index.base.valid() {
                let base: *const ConstantOp =
                    (*(*this).matcher_).TryCast_ConstantOp(V_AnyOrNone::new_OpIndex(base_idx));
                if !base.is_null()
                    && turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674(
                        (*base).kind,
                        turboshaft_any_of_Kind_Kind_b47f9::new(
                            &constant_op_kind::kHeapObject,
                            &constant_op_kind::kCompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map_)
                        && op_eq_ab0f(
                            loaded_rep,
                            any_of_0832::new(
                                &MemoryRepresentation::TaggedPointer(),
                                &MemoryRepresentation::AnyTagged(),
                            ),
                        )
                    {
                        let pkind = PipelineData::pipeline_kind(Assembler_GraphVisitor_01e4::data(Self::Asm(this)));
                        if !(*this).broker.is_null() {
                            let mut scope = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut scope, (*this).broker, true);
                            let _scope = rt::guard(&raw mut scope);
                            let map = TryMakeRef_Map_Tagged_Map(
                                (*this).broker,
                                HeapObject::map(ConstantOp::handle(base).op_arrow().op_arrow()),
                                GetOrCreateDataFlags::new(),
                            );
                            if Self::MapLoadCanBeConstantFolded(this, map) {
                                return AssemblerOpInterface_af8c::HeapConstant_Map(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    MapRef::object(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow())),
                                )
                                .base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String_, length_)
                        && op_eq(loaded_rep, MemoryRepresentation::Uint32())
                    {
                        let pkind = PipelineData::pipeline_kind(Assembler_GraphVisitor_01e4::data(Self::Asm(this)));
                        if !(*this).broker.is_null() {
                            let mut scope = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut scope, (*this).broker, true);
                            let _scope_2 = rt::guard(&raw mut scope);
                            let ref_ = TryMakeRef_HeapObject(
                                (*this).broker,
                                ConstantOp::handle(base),
                                GetOrCreateDataFlags::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::IsString(OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(
                                    &mut ref_.op_arrow(),
                                ) as *const ObjectRef)
                            {
                                return AssemblerOpInterface_af8c::Word32Constant_u32(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_161e
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    StringRef::length(&ObjectRef::AsString(
                                        OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut ref_.op_arrow())
                                            as *const ObjectRef,
                                    )),
                                )
                                .base;
                            }
                        }
                    }
                }
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher_).Is_c22b(V_AnyOrNone::new_OpIndex(base_idx)) {
                let base: *const WordBinopOp = (*(*this).matcher_).Cast_WordBinopOp(V_AnyOrNone::new_OpIndex(base_idx));
                base_idx = WordBinopOp::left_Word(base).base;
                index = OptionalOpIndex::new_OpIndex(WordBinopOp::right_Word(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface_af8c::Load(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    base_idx,
                    index,
                    kind,
                    loaded_rep,
                    result_rep,
                    offset,
                    element_scale,
                );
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
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceSimd256Extract128Lane(this: *mut Self, input: V_Simd256, lane: u8) -> V_Simd128 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let constant_input =
                Operation::TryCast_Simd256ConstantOp(Assembler_GraphVisitor_edd0::Get(Self::Asm(this), input.base));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterface_d6e9::Simd128Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        array_u8_32::data_const(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterface_d6e9::Simd128Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        array_u8_32::op_index(&raw const (*constant_input).value, (kSimd256Size / 2) as usize),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        V_Simd128::new_OpIndex(UniformReducerAdapter_cbd2::ReduceSimd256Extract128Lane_V_Simd256_u8(
            this as *mut UniformReducerAdapter_cbd2,
            input,
            lane,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceSimd256Extract128Lane(this: *mut Self, input: V_Simd256, lane: u8) -> V_Simd128 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let constant_input =
                Operation::TryCast_Simd256ConstantOp(Assembler_GraphVisitor_01e4::Get(Self::Asm(this), input.base));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterface_af8c::Simd128Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        array_u8_32::data_const(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterface_af8c::Simd128Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        array_u8_32::op_index(&raw const (*constant_input).value, (kSimd256Size / 2) as usize),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        V_Simd128::new_OpIndex(UniformReducerAdapter_8c77::ReduceSimd256Extract128Lane_V_Simd256_u8(
            this as *mut UniformReducerAdapter_8c77,
            input,
            lane,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceCompareEqual(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if left.base.op_eq(right.base) && !rep.base.IsFloat() {
            return AssemblerOpInterface_d6e9::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                1,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(left)));
            right = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(right)));
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right))
        {
            return Self::ReduceCompareEqual(this, right, left, rep);
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right)) {
            if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left)) {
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
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 == k2) as i32,
                            );
                        }
                        let mut o1 = Handle_HeapObject::new();
                        let mut o2 = Handle_HeapObject::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            let mut unparked = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut unparked, (*this).broker, true);
                            let _unparked = rt::guard(&raw mut unparked);
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                    }
                    2 => {
                        let mut k1 = 0.0f32;
                        let mut k2 = 0.0f32;
                        if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 == k2) as i32,
                            );
                        }
                    }
                    3 => {
                        let mut k1 = 0.0f64;
                        let mut k2 = 0.0f64;
                        if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (k1 == k2) as i32,
                            );
                        }
                    }
                    4 => 'switch: {
                        let mut o1 = Handle_HeapObject::new();
                        let mut o2 = Handle_HeapObject::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            let mut unparked = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut unparked, (*this).broker, true);
                            let _unparked_2 = rt::guard(&raw mut unparked);
                            if IsString_Tagged_HeapObject(o1.op_deref()) && IsString_Tagged_HeapObject(o2.op_deref()) {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface_d6e9::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                        if (Self::TryMatchHeapObject(this, left, 0)
                            && (*(*this).matcher_).Is_eac0(V_AnyOrNone::new_Any(right)))
                            || (Self::TryMatchHeapObject(this, right, 0)
                                && (*(*this).matcher_).Is_eac0(V_AnyOrNone::new_Any(left)))
                        {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface_d6e9::Word32Constant(
                                &raw mut (*Self::Asm(this))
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
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            if rep.base.IsWord() {
                let rep_w = WordRepresentation::new_RegisterRepresentation(rep);
                // x - y == 0  =>  x == y
                let mut x = V_Word::new();
                let mut y = V_Word::new();
                if OperationMatcher::MatchWordSub_Word((*this).matcher_, left, &raw mut x, &raw mut y, rep_w)
                    && (*(*this).matcher_).MatchZero(right)
                {
                    return Self::ReduceCompareEqual(this, V_Any::new_Word(x), V_Any::new_Word(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V_Word::new();
                let mut x = V_Word::new();
                let mut mask_op = V_Word::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::MatchBitwiseAnd_Word(
                    (*this).matcher_,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher_).MatchConstantRightShift_Word(
                    V_Any::new_Word(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    V_Any::new_Word(mask_op),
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
                    return Self::ReduceCompareEqual(
                        this,
                        V_Any::new_Word(AssemblerOpInterface_d6e9::WordBitwiseAnd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            x,
                            AssemblerOpInterface_d6e9::WordConstant(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                mask.wrapping_shl(shift_amount as u32),
                                rep_w,
                            ),
                            rep_w,
                        )),
                        V_Any::new_Word(AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            k.wrapping_shl(shift_amount as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V_Word::new();
                let mut k1: u16 = 0;
                let mut k2: isize = 0;
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut k1,
                ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                    && Self::CountLeadingSignBits(k2, rep_w) > k1
                    && (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(left))).saturated_use_count.Is(0)
                {
                    return AssemblerOpInterface_d6e9::Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        V_Any::new_Word(x),
                        V_Any::new_Word(AssemblerOpInterface_d6e9::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // Map 64bit to 32bit equals.
                if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                    let mut left_sign_extended = optional_bool::new();
                    let mut right_sign_extended = optional_bool::new();
                    if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                        && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                    {
                        if op_eq_bool_bool_0(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface_d6e9::Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_e067
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Any::new_Word32(Self::UndoWord32ToWord64Conversion(
                                    this,
                                    V_Word::new_Word64(V_Word64::Cast_Any(left)),
                                )),
                                V_Any::new_Word32(Self::UndoWord32ToWord64Conversion(
                                    this,
                                    V_Word::new_Word64(V_Word64::Cast_Any(right)),
                                )),
                                WordRepresentation::Word32().base,
                            );
                        }
                    }
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_cbd2::ReduceComparison_V_Any_V_Any_Kind_52a2(
            this as *mut UniformReducerAdapter_cbd2,
            left,
            right,
            comparison_op_kind::kEqual,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceCompareEqual(
        this: *mut Self,
        mut left: V_Any,
        mut right: V_Any,
        rep: RegisterRepresentation,
    ) -> V_Word32 {
        if left.base.op_eq(right.base) && !rep.base.IsFloat() {
            return AssemblerOpInterface_af8c::Word32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                1,
            );
        }
        if op_eq_MaybeRegisterRepresentation(rep.base, WordRepresentation::Word32().base.base) {
            left = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(left)));
            right = V_Any::new_Word(Self::TryRemoveWord32ToWord64Conversion(this, V_Word::Cast_Any(right)));
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left))
            && !(*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right))
        {
            return Self::ReduceCompareEqual(this, right, left, rep);
        }
        if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(right)) {
            if (*(*this).matcher_).Is_ConstantOp(V_AnyOrNone::new_Any(left)) {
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
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                (k1 == k2) as i32,
                            );
                        }
                        let mut o1 = Handle_HeapObject::new();
                        let mut o2 = Handle_HeapObject::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            let mut unparked = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut unparked, (*this).broker, true);
                            let _unparked = rt::guard(&raw mut unparked);
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                    }
                    2 => {
                        let mut k1 = 0.0f32;
                        let mut k2 = 0.0f32;
                        if (*(*this).matcher_).MatchFloat32Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat32Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                (k1 == k2) as i32,
                            );
                        }
                    }
                    3 => {
                        let mut k1 = 0.0f64;
                        let mut k2 = 0.0f64;
                        if (*(*this).matcher_).MatchFloat64Constant(left, &raw mut k1)
                            && (*(*this).matcher_).MatchFloat64Constant(right, &raw mut k2)
                        {
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                (k1 == k2) as i32,
                            );
                        }
                    }
                    4 => 'switch: {
                        let mut o1 = Handle_HeapObject::new();
                        let mut o2 = Handle_HeapObject::new();
                        if (*(*this).matcher_).MatchHeapConstant(left, &raw mut o1)
                            && (*(*this).matcher_).MatchHeapConstant(right, &raw mut o2)
                        {
                            let mut unparked = rt::room!(UnparkedScopeIfNeeded);
                            UnparkedScopeIfNeeded::ctor(&raw mut unparked, (*this).broker, true);
                            let _unparked_2 = rt::guard(&raw mut unparked);
                            if IsString_Tagged_HeapObject(o1.op_deref()) && IsString_Tagged_HeapObject(o2.op_deref()) {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface_af8c::Word32Constant(
                                        &raw mut (*Self::Asm(this))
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
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                        if (Self::TryMatchHeapObject(this, left, 0)
                            && (*(*this).matcher_).Is_eac0(V_AnyOrNone::new_Any(right)))
                            || (Self::TryMatchHeapObject(this, right, 0)
                                && (*(*this).matcher_).Is_eac0(V_AnyOrNone::new_Any(left)))
                        {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface_af8c::Word32Constant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                0,
                            );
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
                let mut x = V_Word::new();
                let mut y = V_Word::new();
                if OperationMatcher::MatchWordSub_Word((*this).matcher_, left, &raw mut x, &raw mut y, rep_w)
                    && (*(*this).matcher_).MatchZero(right)
                {
                    return Self::ReduceCompareEqual(this, V_Any::new_Word(x), V_Any::new_Word(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V_Word::new();
                let mut x = V_Word::new();
                let mut mask_op = V_Word::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::MatchBitwiseAnd_Word(
                    (*this).matcher_,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher_).MatchConstantRightShift_Word(
                    V_Any::new_Word(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
                    V_Any::new_Word(mask_op),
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
                    return Self::ReduceCompareEqual(
                        this,
                        V_Any::new_Word(AssemblerOpInterface_af8c::WordBitwiseAnd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            x,
                            AssemblerOpInterface_af8c::WordConstant(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                mask.wrapping_shl(shift_amount as u32),
                                rep_w,
                            ),
                            rep_w,
                        )),
                        V_Any::new_Word(AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            k.wrapping_shl(shift_amount as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V_Word::new();
                let mut k1: u16 = 0;
                let mut k2: isize = 0;
                if (*(*this).matcher_).MatchConstantShiftRightArithmeticShiftOutZeros_Word(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut k1,
                ) && (*(*this).matcher_).MatchIntegralWordConstant(right, rep_w, &raw mut k2)
                    && Self::CountLeadingSignBits(k2, rep_w) > k1
                    && (*(*(*this).matcher_).Get(V_AnyOrNone::new_Any(left))).saturated_use_count.Is(0)
                {
                    return AssemblerOpInterface_af8c::Equal(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        V_Any::new_Word(x),
                        V_Any::new_Word(AssemblerOpInterface_af8c::WordConstant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            Unsigned_isize(k2).wrapping_shl(k1 as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // Map 64bit to 32bit equals.
                if op_eq_MaybeRegisterRepresentation(rep_w.base.base, WordRepresentation::Word64().base.base) {
                    let mut left_sign_extended = optional_bool::new();
                    let mut right_sign_extended = optional_bool::new();
                    if Self::IsWord32ConvertedToWord64(this, left, &raw mut left_sign_extended)
                        && Self::IsWord32ConvertedToWord64(this, right, &raw mut right_sign_extended)
                    {
                        if op_eq_bool_bool_0(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface_af8c::Equal(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                                V_Any::new_Word32(Self::UndoWord32ToWord64Conversion(
                                    this,
                                    V_Word::new_Word64(V_Word64::Cast_Any(left)),
                                )),
                                V_Any::new_Word32(Self::UndoWord32ToWord64Conversion(
                                    this,
                                    V_Word::new_Word64(V_Word64::Cast_Any(right)),
                                )),
                                WordRepresentation::Word32().base,
                            );
                        }
                    }
                }
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_8c77::ReduceComparison_V_Any_V_Any_Kind_a6bf(
            this as *mut UniformReducerAdapter_8c77,
            left,
            right,
            comparison_op_kind::kEqual,
            rep,
        ))
    }
}

impl MachineOptimizationReducer_c419 {
    // Try to match a constant and add it to `offset`. Return `true` if
    // successful.
    #[inline]
    pub unsafe fn TryAdjustOffset(
        this: *mut Self,
        offset: *mut i32,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::Is_ConstantOp(maybe_constant) {
            return false;
        }
        let constant: *const ConstantOp = Operation::Cast_ConstantOp_const(maybe_constant);
        if op_ne_MaybeRegisterRepresentation((*constant).rep.base, WordRepresentation::WordPtr().base.base)
            || !ConstantOp::IsIntegral(constant)
        {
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
        if diff <= i32::MAX.wrapping_shr(element_scale as u32) as isize
            && diff >= i32::MIN.wrapping_shr(element_scale as u32) as isize
            && !SignedAddOverflow32(
                *offset,
                Unsigned_isize(diff).wrapping_shl(element_scale as u32) as i32,
                &raw mut new_offset,
            )
        {
            *offset = new_offset;
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryAdjustOffset(
        this: *mut Self,
        offset: *mut i32,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::Is_ConstantOp(maybe_constant) {
            return false;
        }
        let constant: *const ConstantOp = Operation::Cast_ConstantOp_const(maybe_constant);
        if op_ne_MaybeRegisterRepresentation((*constant).rep.base, WordRepresentation::WordPtr().base.base)
            || !ConstantOp::IsIntegral(constant)
        {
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
        if diff <= i32::MAX.wrapping_shr(element_scale as u32) as isize
            && diff >= i32::MIN.wrapping_shr(element_scale as u32) as isize
            && !SignedAddOverflow32(
                *offset,
                Unsigned_isize(diff).wrapping_shl(element_scale as u32) as i32,
                &raw mut new_offset,
            )
        {
            *offset = new_offset;
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryAdjustIndex(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::Is_ConstantOp(maybe_constant) {
            return false;
        }
        let constant: *const ConstantOp = Operation::Cast_ConstantOp_const(maybe_constant);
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
            *index = AssemblerOpInterface_d6e9::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                new_index,
            )
            .base;
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryAdjustIndex(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::Is_ConstantOp(maybe_constant) {
            return false;
        }
        let constant: *const ConstantOp = Operation::Cast_ConstantOp_const(maybe_constant);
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
            *index = AssemblerOpInterface_af8c::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                new_index,
            )
            .base;
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryAdjustElementScale(this: *mut Self, element_scale: *mut u8, maybe_constant: OpIndex) -> bool {
        let mut diff: usize = 0;
        if !(*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_OpIndex(maybe_constant),
            WordRepresentation::WordPtr(),
            &raw mut diff,
            std::ptr::null_mut::<isize>(),
        ) {
            return false;
        }
        if diff < (WordRepresentation::WordPtr().base.base.bit_width() as usize).wrapping_sub(*element_scale as usize) {
            *element_scale = (*element_scale).wrapping_add(diff as u8);
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryAdjustElementScale(this: *mut Self, element_scale: *mut u8, maybe_constant: OpIndex) -> bool {
        let mut diff: usize = 0;
        if !(*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_OpIndex(maybe_constant),
            WordRepresentation::WordPtr(),
            &raw mut diff,
            std::ptr::null_mut::<isize>(),
        ) {
            return false;
        }
        if diff < (WordRepresentation::WordPtr().base.base.bit_width() as usize).wrapping_sub(*element_scale as usize) {
            *element_scale = (*element_scale).wrapping_add(diff as u8);
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    // Fold away operations in the computation of `index` while preserving the
    // value of `(index << element_scale) + offset)` by updating `offset`,
    // `element_scale` and returning the updated `index`.
    // Return `OpIndex::Invalid()` if the resulting index is zero.
    #[inline]
    pub unsafe fn ReduceMemoryIndex(
        this: *mut Self,
        mut index: OpIndex,
        offset: *mut i32,
        element_scale: *mut u8,
    ) -> OpIndex {
        while index.valid() {
            let index_op: *const Operation = (*(*this).matcher_).Get(V_AnyOrNone::new_OpIndex(index));
            if Self::TryAdjustOffset(this, offset, index_op, *element_scale) {
                index = OpIndex::Invalid();
                *element_scale = 0;
            } else if Self::TryAdjustIndex(this, *offset, &raw mut index, index_op, *element_scale) {
                *element_scale = 0;
                *offset = 0;
                // This function cannot optimize the index further since at this point
                // it's just a WordPtrConstant.
                return index;
            } else {
                let shift_op = Operation::TryCast_ShiftOp_const(index_op);
                if !shift_op.is_null() {
                    if (*shift_op).kind == shift_op_kind::kShiftLeft
                        && Self::TryAdjustElementScale(this, element_scale, ShiftOp::right(shift_op).base)
                    {
                        index = ShiftOp::left_Word(shift_op).base;
                        continue;
                    }
                } else {
                    let binary_op = Operation::TryCast_WordBinopOp_const(index_op);
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `Change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if (*binary_op).kind == word_binop_op_kind::kAdd
                            && Self::TryAdjustOffset(
                                this,
                                offset,
                                (*(*this).matcher_).Get(V_AnyOrNone::new_Word(WordBinopOp::right_Word(binary_op))),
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
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceMemoryIndex(
        this: *mut Self,
        mut index: OpIndex,
        offset: *mut i32,
        element_scale: *mut u8,
    ) -> OpIndex {
        while index.valid() {
            let index_op: *const Operation = (*(*this).matcher_).Get(V_AnyOrNone::new_OpIndex(index));
            if Self::TryAdjustOffset(this, offset, index_op, *element_scale) {
                index = OpIndex::Invalid();
                *element_scale = 0;
            } else if Self::TryAdjustIndex(this, *offset, &raw mut index, index_op, *element_scale) {
                *element_scale = 0;
                *offset = 0;
                // This function cannot optimize the index further since at this point
                // it's just a WordPtrConstant.
                return index;
            } else {
                let shift_op = Operation::TryCast_ShiftOp_const(index_op);
                if !shift_op.is_null() {
                    if (*shift_op).kind == shift_op_kind::kShiftLeft
                        && Self::TryAdjustElementScale(this, element_scale, ShiftOp::right(shift_op).base)
                    {
                        index = ShiftOp::left_Word(shift_op).base;
                        continue;
                    }
                } else {
                    let binary_op = Operation::TryCast_WordBinopOp_const(index_op);
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `Change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if (*binary_op).kind == word_binop_op_kind::kAdd
                            && Self::TryAdjustOffset(
                                this,
                                offset,
                                (*(*this).matcher_).Get(V_AnyOrNone::new_Word(WordBinopOp::right_Word(binary_op))),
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
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsFloat32ConvertedToFloat64(this: *mut Self, value: V_Any) -> bool {
        let mut input = V_Float32::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            value,
            ValueMatch_Float32_1::new(&raw mut input),
            detail_OptionMatch_Kind_60f0b::new(change_op_kind::kFloatConversion),
            OptionMatch_Assumption::new(),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float32()),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float64()),
        ) {
            return true;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(value, &raw mut c) && DoubleToFloat32(c) as f64 == c {
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsFloat32ConvertedToFloat64(this: *mut Self, value: V_Any) -> bool {
        let mut input = V_Float32::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            value,
            ValueMatch_Float32_1::new(&raw mut input),
            detail_OptionMatch_Kind_60f0b::new(change_op_kind::kFloatConversion),
            OptionMatch_Assumption::new(),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float32()),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float64()),
        ) {
            return true;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(value, &raw mut c) && DoubleToFloat32(c) as f64 == c {
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn UndoFloat32ToFloat64Conversion(this: *mut Self, value: V_Float64) -> V_Float32 {
        let mut input = V_Float32::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            V_Any::new_Float64(value),
            ValueMatch_Float32_1::new(&raw mut input),
            detail_OptionMatch_Kind_60f0b::new(change_op_kind::kFloatConversion),
            OptionMatch_Assumption::new(),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float32()),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float64(value), &raw mut c)
            && DoubleToFloat32(c) as f64 == c
        {
            return AssemblerOpInterface_d6e9::Float32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                DoubleToFloat32(c),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn UndoFloat32ToFloat64Conversion(this: *mut Self, value: V_Float64) -> V_Float32 {
        let mut input = V_Float32::new();
        if OperationMatcher::MatchChange_Float32(
            (*this).matcher_,
            V_Any::new_Float64(value),
            ValueMatch_Float32_1::new(&raw mut input),
            detail_OptionMatch_Kind_60f0b::new(change_op_kind::kFloatConversion),
            OptionMatch_Assumption::new(),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float32()),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher_).MatchFloat64Constant(V_Any::new_Float64(value), &raw mut c)
            && DoubleToFloat32(c) as f64 == c
        {
            return AssemblerOpInterface_af8c::Float32Constant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                DoubleToFloat32(c),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsBit(this: *mut Self, value: V_Word) -> bool {
        (*(*this).matcher_).Is_ComparisonOp(V_AnyOrNone::new_Word(value))
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsBit(this: *mut Self, value: V_Word) -> bool {
        (*(*this).matcher_).Is_ComparisonOp(V_AnyOrNone::new_Word(value))
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsInt8(this: *mut Self, value: V_Word) -> bool {
        let op: *const LoadOp = (*(*this).matcher_).TryCast_LoadOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return op_eq((*op).loaded_rep, MemoryRepresentation::Int8());
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsInt8(this: *mut Self, value: V_Word) -> bool {
        let op: *const LoadOp = (*(*this).matcher_).TryCast_LoadOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return op_eq((*op).loaded_rep, MemoryRepresentation::Int8());
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsInt16(this: *mut Self, value: V_Word) -> bool {
        let op: *const LoadOp = (*(*this).matcher_).TryCast_LoadOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return op_eq_ab0f(
                (*op).loaded_rep,
                any_of_0832::new(&MemoryRepresentation::Int16(), &MemoryRepresentation::Int8()),
            );
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsInt16(this: *mut Self, value: V_Word) -> bool {
        let op: *const LoadOp = (*(*this).matcher_).TryCast_LoadOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return op_eq_ab0f(
                (*op).loaded_rep,
                any_of_0832::new(&MemoryRepresentation::Int16(), &MemoryRepresentation::Int8()),
            );
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsWord32ConvertedToWord64(this: *mut Self, value: V_Any, sign_extended: *mut optional_bool) -> bool {
        let change_op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Any(value));
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, WordRepresentation::Word32().base.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, WordRepresentation::Word64().base.base)
            {
                if (*change_op).kind == change_op_kind::kSignExtend {
                    if !sign_extended.is_null() {
                        *sign_extended = optional_bool::new_bool_0(true);
                    }
                    return true;
                } else if (*change_op).kind == change_op_kind::kZeroExtend {
                    if !sign_extended.is_null() {
                        *sign_extended = optional_bool::new_bool_0(false);
                    }
                    return true;
                }
            }
        }
        let mut c: isize = 0;
        if (*(*this).matcher_).MatchIntegralWord64Constant(value, &raw mut c) && c >= i32::MIN as isize {
            if c < 0 {
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new_bool_0(true);
                }
                return true;
            } else if c <= i32::MAX as isize {
                // Sign- and zero-extension produce the same result.
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new();
                }
                return true;
            } else if c <= u32::MAX as isize {
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new_bool_0(false);
                }
                return true;
            }
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsWord32ConvertedToWord64(this: *mut Self, value: V_Any, sign_extended: *mut optional_bool) -> bool {
        let change_op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Any(value));
        if !change_op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*change_op).from.base, WordRepresentation::Word32().base.base)
                && op_eq_MaybeRegisterRepresentation((*change_op).to.base, WordRepresentation::Word64().base.base)
            {
                if (*change_op).kind == change_op_kind::kSignExtend {
                    if !sign_extended.is_null() {
                        *sign_extended = optional_bool::new_bool_0(true);
                    }
                    return true;
                } else if (*change_op).kind == change_op_kind::kZeroExtend {
                    if !sign_extended.is_null() {
                        *sign_extended = optional_bool::new_bool_0(false);
                    }
                    return true;
                }
            }
        }
        let mut c: isize = 0;
        if (*(*this).matcher_).MatchIntegralWord64Constant(value, &raw mut c) && c >= i32::MIN as isize {
            if c < 0 {
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new_bool_0(true);
                }
                return true;
            } else if c <= i32::MAX as isize {
                // Sign- and zero-extension produce the same result.
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new();
                }
                return true;
            } else if c <= u32::MAX as isize {
                if !sign_extended.is_null() {
                    *sign_extended = optional_bool::new_bool_0(false);
                }
                return true;
            }
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn UndoWord32ToWord64Conversion(this: *mut Self, value: V_Word) -> V_Word32 {
        let op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return V_Word32::Cast_Untagged(ChangeOp::input_Untagged(op));
        }
        AssemblerOpInterface_d6e9::Word32Constant_u32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
            ConstantOp::word32((*(*this).matcher_).Cast_ConstantOp(V_AnyOrNone::new_Word(value))),
        )
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn UndoWord32ToWord64Conversion(this: *mut Self, value: V_Word) -> V_Word32 {
        let op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            return V_Word32::Cast_Untagged(ChangeOp::input_Untagged(op));
        }
        AssemblerOpInterface_af8c::Word32Constant_u32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
            ConstantOp::word32((*(*this).matcher_).Cast_ConstantOp(V_AnyOrNone::new_Word(value))),
        )
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn TryRemoveWord32ToWord64Conversion(this: *mut Self, value: V_Word) -> V_Word {
        let op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*op).from.base, WordRepresentation::Word32().base.base)
                && op_eq_MaybeRegisterRepresentation((*op).to.base, WordRepresentation::Word64().base.base)
                && turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_96590(
                    (*op).kind,
                    turboshaft_any_of_Kind_Kind_f3bdb::new(&change_op_kind::kZeroExtend, &change_op_kind::kSignExtend),
                )
            {
                return V_Word::new_Word32(V_Word32::Cast_Untagged(ChangeOp::input_Untagged(op)));
            }
        }
        value
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn TryRemoveWord32ToWord64Conversion(this: *mut Self, value: V_Word) -> V_Word {
        let op: *const ChangeOp = (*(*this).matcher_).TryCast_ChangeOp(V_AnyOrNone::new_Word(value));
        if !op.is_null() {
            if op_eq_MaybeRegisterRepresentation((*op).from.base, WordRepresentation::Word32().base.base)
                && op_eq_MaybeRegisterRepresentation((*op).to.base, WordRepresentation::Word64().base.base)
                && turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_96590(
                    (*op).kind,
                    turboshaft_any_of_Kind_Kind_f3bdb::new(&change_op_kind::kZeroExtend, &change_op_kind::kSignExtend),
                )
            {
                return V_Word::new_Word32(V_Word32::Cast_Untagged(ChangeOp::input_Untagged(op)));
            }
        }
        value
    }
}

impl MachineOptimizationReducer_c419 {
    // Reduce the given value under the assumption that only the bits set in
    // `truncation_mask` will be observed.
    #[inline]
    pub unsafe fn ReduceWithTruncation(
        this: *mut Self,
        value: V_Word,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V_Word {
        let mut input = V_Word::new();
        let mut mask = V_Word::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::MatchBitwiseAnd_Word(
            (*this).matcher_,
            V_Any::new_Word(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::ReduceWithTruncation(this, input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V_Word::new();
        let mut right_shift_kind: ShiftOp_Kind = 0;
        let mut left_shift_input = V_Word::new();
        if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
            V_Any::new_Word(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::IsRightShift(right_shift_kind)
            && (*(*this).matcher_).MatchConstantShift_Word(
                V_Any::new_Word(left_shift),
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
                let shift_amount = AssemblerOpInterface_d6e9::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    right_shift_amount.wrapping_sub(left_shift_amount),
                );
                return AssemblerOpInterface_d6e9::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    left_shift_input,
                    ConstOrV_Word32_u32::new_Word32(shift_amount),
                    right_shift_kind,
                    value_rep,
                );
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = AssemblerOpInterface_d6e9::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    left_shift_amount.wrapping_sub(right_shift_amount),
                );
                return AssemblerOpInterface_d6e9::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    left_shift_input,
                    ConstOrV_Word32_u32::new_Word32(shift_amount),
                    shift_op_kind::kShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceWithTruncation(
        this: *mut Self,
        value: V_Word,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V_Word {
        let mut input = V_Word::new();
        let mut mask = V_Word::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::MatchBitwiseAnd_Word(
            (*this).matcher_,
            V_Any::new_Word(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher_).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::ReduceWithTruncation(this, input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V_Word::new();
        let mut right_shift_kind: ShiftOp_Kind = 0;
        let mut left_shift_input = V_Word::new();
        if (*(*this).matcher_).MatchConstantShift_Word_Kind_ptr(
            V_Any::new_Word(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::IsRightShift(right_shift_kind)
            && (*(*this).matcher_).MatchConstantShift_Word(
                V_Any::new_Word(left_shift),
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
                let shift_amount = AssemblerOpInterface_af8c::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    right_shift_amount.wrapping_sub(left_shift_amount),
                );
                return AssemblerOpInterface_af8c::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    left_shift_input,
                    ConstOrV_Word32_u32::new_Word32(shift_amount),
                    right_shift_kind,
                    value_rep,
                );
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = AssemblerOpInterface_af8c::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    left_shift_amount.wrapping_sub(right_shift_amount),
                );
                return AssemblerOpInterface_af8c::Shift(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    left_shift_input,
                    ConstOrV_Word32_u32::new_Word32(shift_amount),
                    shift_op_kind::kShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceSignedDiv(this: *mut Self, left: V_Word, right: isize, rep: WordRepresentation) -> V_Word {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface_d6e9::WordSub(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_d6e9::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    0,
                    rep,
                ),
                left,
                rep,
            );
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / MinSignedValue  =>  left == MinSignedValue
        if right == rep.MinSignedValue() {
            let equal_op = AssemblerOpInterface_d6e9::Equal(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                V_Any::new_Word(left),
                V_Any::new_Word(AssemblerOpInterface_d6e9::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    right as usize,
                    rep,
                )),
                rep.base,
            );
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base) {
                return V_Word::new_Word64(AssemblerOpInterface_d6e9::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(equal_op),
                ));
            } else {
                return V_Word::new_Word32(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface_d6e9::WordSub(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_d6e9::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    0,
                    rep,
                ),
                Self::ReduceSignedDiv(this, left, Abs_isize(right) as isize, rep),
                rep,
            );
        }
        let mut quotient = left;
        if IsPowerOfTwo_isize(right) {
            let shift = WhichPowerOfTwo_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface_d6e9::ShiftRightArithmetic(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    quotient,
                    ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
                    rep,
                );
            }
            quotient = AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                quotient,
                ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)),
                rep,
            );
            quotient = AssemblerOpInterface_d6e9::WordAdd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                quotient,
                left,
                rep,
            );
            quotient = AssemblerOpInterface_d6e9::ShiftRightArithmetic(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                quotient,
                ConstOrV_Word32_u32::new(shift),
                rep,
            );
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_c419_ReduceSignedDiv_Lambda { this_: this, left };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_c419_ReduceSignedDiv_Lambda::call_i32(
                &raw const LowerToMul,
                right as i32,
                WordRepresentation::Word32(),
            )
        } else {
            MachineOptimizationReducer_c419_ReduceSignedDiv_Lambda::call_isize(
                &raw const LowerToMul,
                right,
                WordRepresentation::Word64(),
            )
        }
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceSignedDiv(this: *mut Self, left: V_Word, right: isize, rep: WordRepresentation) -> V_Word {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface_af8c::WordSub(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                AssemblerOpInterface_af8c::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    0,
                    rep,
                ),
                left,
                rep,
            );
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / MinSignedValue  =>  left == MinSignedValue
        if right == rep.MinSignedValue() {
            let equal_op = AssemblerOpInterface_af8c::Equal(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                V_Any::new_Word(left),
                V_Any::new_Word(AssemblerOpInterface_af8c::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    right as usize,
                    rep,
                )),
                rep.base,
            );
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word64().base.base) {
                return V_Word::new_Word64(AssemblerOpInterface_af8c::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(equal_op),
                ));
            } else {
                return V_Word::new_Word32(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface_af8c::WordSub(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                AssemblerOpInterface_af8c::WordConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    0,
                    rep,
                ),
                Self::ReduceSignedDiv(this, left, Abs_isize(right) as isize, rep),
                rep,
            );
        }
        let mut quotient = left;
        if IsPowerOfTwo_isize(right) {
            let shift = WhichPowerOfTwo_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface_af8c::ShiftRightArithmetic(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    quotient,
                    ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
                    rep,
                );
            }
            quotient = AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                quotient,
                ConstOrV_Word32_u32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)),
                rep,
            );
            quotient = AssemblerOpInterface_af8c::WordAdd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                quotient,
                left,
                rep,
            );
            quotient = AssemblerOpInterface_af8c::ShiftRightArithmetic(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                quotient,
                ConstOrV_Word32_u32::new(shift),
                rep,
            );
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_9b84_ReduceSignedDiv_Lambda { this_: this, left };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_9b84_ReduceSignedDiv_Lambda::call_i32(
                &raw const LowerToMul,
                right as i32,
                WordRepresentation::Word32(),
            )
        } else {
            MachineOptimizationReducer_9b84_ReduceSignedDiv_Lambda::call_isize(
                &raw const LowerToMul,
                right,
                WordRepresentation::Word64(),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_9b84_ReduceSignedDiv_Lambda {
    pub this_: *mut MachineOptimizationReducer_9b84,
    pub left: V_Word,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_c419_ReduceSignedDiv_Lambda {
    pub this_: *mut MachineOptimizationReducer_c419,
    pub left: V_Word,
}

impl MachineOptimizationReducer_c419_ReduceSignedDiv_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, right: i32, rep: WordRepresentation) -> V_Word {
        let magic = SignedDivisionByConstant_i32(right);
        let mut quotient = AssemblerOpInterface_d6e9::IntMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                magic.multiplier as usize,
                rep,
            ),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface_d6e9::WordAdd(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface_d6e9::ShiftRightLogical(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
            rep,
        );
        AssemblerOpInterface_d6e9::WordAdd(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_d6e9::ShiftRightArithmetic(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }

    #[inline]
    pub unsafe fn call_isize(this: *const Self, right: isize, rep: WordRepresentation) -> V_Word {
        let magic = SignedDivisionByConstant_isize(right);
        let mut quotient = AssemblerOpInterface_d6e9::IntMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                magic.multiplier as usize,
                rep,
            ),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface_d6e9::WordAdd(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface_d6e9::ShiftRightLogical(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
            rep,
        );
        AssemblerOpInterface_d6e9::WordAdd(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_d6e9::ShiftRightArithmetic(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }
}

impl MachineOptimizationReducer_9b84_ReduceSignedDiv_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, right: i32, rep: WordRepresentation) -> V_Word {
        let magic = SignedDivisionByConstant_i32(right);
        let mut quotient = AssemblerOpInterface_af8c::IntMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                magic.multiplier as usize,
                rep,
            ),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface_af8c::WordAdd(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface_af8c::ShiftRightLogical(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
            rep,
        );
        AssemblerOpInterface_af8c::WordAdd(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_af8c::ShiftRightArithmetic(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }

    #[inline]
    pub unsafe fn call_isize(this: *const Self, right: isize, rep: WordRepresentation) -> V_Word {
        let magic = SignedDivisionByConstant_isize(right);
        let mut quotient = AssemblerOpInterface_af8c::IntMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                magic.multiplier as usize,
                rep,
            ),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface_af8c::WordAdd(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface_af8c::ShiftRightLogical(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            ConstOrV_Word32_u32::new((rep.base.base.bit_width() as i32).wrapping_sub(1) as u32),
            rep,
        );
        AssemblerOpInterface_af8c::WordAdd(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_af8c::ShiftRightArithmetic(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceUnsignedDiv(
        this: *mut Self,
        mut left: V_Word,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V_Word {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if IsPowerOfTwo_usize(right) {
            return AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                left,
                ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right) as u32),
                rep,
            );
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = CountTrailingZeros_usize_64(right);
        left = AssemblerOpInterface_d6e9::ShiftRightLogical(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
            left,
            ConstOrV_Word32_u32::new(shift),
            rep,
        );
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_c419_ReduceUnsignedDiv_Lambda { this_: this, left, shift };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_c419_ReduceUnsignedDiv_Lambda::call_u32(
                &raw const LowerToMul,
                right as u32,
                WordRepresentation::Word32(),
            )
        } else {
            MachineOptimizationReducer_c419_ReduceUnsignedDiv_Lambda::call_usize(
                &raw const LowerToMul,
                right,
                WordRepresentation::Word64(),
            )
        }
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceUnsignedDiv(
        this: *mut Self,
        mut left: V_Word,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V_Word {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                0,
                rep,
            );
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if IsPowerOfTwo_usize(right) {
            return AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                left,
                ConstOrV_Word32_u32::new(WhichPowerOfTwo_usize(right) as u32),
                rep,
            );
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = CountTrailingZeros_usize_64(right);
        left = AssemblerOpInterface_af8c::ShiftRightLogical(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
            left,
            ConstOrV_Word32_u32::new(shift),
            rep,
        );
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let LowerToMul = MachineOptimizationReducer_9b84_ReduceUnsignedDiv_Lambda { this_: this, left, shift };
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            MachineOptimizationReducer_9b84_ReduceUnsignedDiv_Lambda::call_u32(
                &raw const LowerToMul,
                right as u32,
                WordRepresentation::Word32(),
            )
        } else {
            MachineOptimizationReducer_9b84_ReduceUnsignedDiv_Lambda::call_usize(
                &raw const LowerToMul,
                right,
                WordRepresentation::Word64(),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_9b84_ReduceUnsignedDiv_Lambda {
    pub this_: *mut MachineOptimizationReducer_9b84,
    pub left: V_Word,
    pub shift: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer_c419_ReduceUnsignedDiv_Lambda {
    pub this_: *mut MachineOptimizationReducer_c419,
    pub left: V_Word,
    pub shift: u32,
}

impl MachineOptimizationReducer_c419_ReduceUnsignedDiv_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, right: u32, rep: WordRepresentation) -> V_Word {
        let mag = UnsignedDivisionByConstant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface_d6e9::UintMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                mag.multiplier as usize,
                rep,
            ),
            rep,
        );
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_d6e9::WordAdd(
                    &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_d6e9::ShiftRightLogical(
                        &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_d6e9::WordSub(
                            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV_Word32_u32::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(mag.shift),
                rep,
            );
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, right: usize, rep: WordRepresentation) -> V_Word {
        let mag = UnsignedDivisionByConstant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface_d6e9::UintMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                .base_GraphVisitor_e067
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_d6e9::WordConstant(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                mag.multiplier,
                rep,
            ),
            rep,
        );
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_d6e9::WordAdd(
                    &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                        .base_GraphVisitor_e067
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_d6e9::ShiftRightLogical(
                        &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                            .base_GraphVisitor_e067
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_d6e9::WordSub(
                            &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                                .base_GraphVisitor_e067
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV_Word32_u32::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface_d6e9::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_c419::Asm((*this).this_))
                    .base_GraphVisitor_e067
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(mag.shift),
                rep,
            );
        }
        quotient
    }
}

impl MachineOptimizationReducer_9b84_ReduceUnsignedDiv_Lambda {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, right: u32, rep: WordRepresentation) -> V_Word {
        let mag = UnsignedDivisionByConstant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface_af8c::UintMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                mag.multiplier as usize,
                rep,
            ),
            rep,
        );
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_af8c::WordAdd(
                    &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_af8c::ShiftRightLogical(
                        &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_af8c::WordSub(
                            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV_Word32_u32::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(mag.shift),
                rep,
            );
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, right: usize, rep: WordRepresentation) -> V_Word {
        let mag = UnsignedDivisionByConstant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface_af8c::UintMulOverflownBits(
            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                .base_GraphVisitor_161e
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*this).left,
            AssemblerOpInterface_af8c::WordConstant(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                mag.multiplier,
                rep,
            ),
            rep,
        );
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_af8c::WordAdd(
                    &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                        .base_GraphVisitor_161e
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    AssemblerOpInterface_af8c::ShiftRightLogical(
                        &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                            .base_GraphVisitor_161e
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_af8c::WordSub(
                            &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                                .base_GraphVisitor_161e
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV_Word32_u32::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV_Word32_u32::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface_af8c::ShiftRightLogical(
                &raw mut (*MachineOptimizationReducer_9b84::Asm((*this).this_))
                    .base_GraphVisitor_161e
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                quotient,
                ConstOrV_Word32_u32::new(mag.shift),
                rep,
            );
        }
        quotient
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn ReduceBranchCondition(
        this: *mut Self,
        mut condition: V_Word32,
        negated: *mut bool,
    ) -> optional_V_Word32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced: bool = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if (*(*this).matcher_).MatchEqual_Word32(V_Any::new_Word32(condition), &raw mut left, &raw mut right)
                && (*(*this).matcher_).MatchZero(V_Any::new_Word32(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if OperationMatcher::MatchWordSub_Word32(
                (*this).matcher_,
                V_Any::new_Word32(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::Word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface_d6e9::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(left),
                    ConstOrV_Word32_u32::new_Word32(right),
                );
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if (*(*this).matcher_).MatchEqual_Word32(V_Any::new_Word32(condition), &raw mut left, &raw mut right) {
                let mut x = V_Word32::new();
                let mut mask = V_Word32::new();
                let mut k1: u32 = 0;
                let mut k2: u32 = 0;
                if OperationMatcher::MatchBitwiseAnd_Word32(
                    (*this).matcher_,
                    V_Any::new_Word32(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::Word32(),
                ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(mask), &raw mut k1)
                    && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(right), &raw mut k2)
                    && k1 == k2
                    && IsPowerOfTwo_u32(k1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V_Word32::new();
            let mut k2_index = V_Word32::new();
            let mut x = V_Word32::new();
            let mut k1_int: i32 = 0;
            let mut k1: u32 = 0;
            let mut k2: u32 = 0;
            if OperationMatcher::MatchBitwiseAnd_Word32(
                (*this).matcher_,
                V_Any::new_Word32(condition),
                &raw mut shift,
                &raw mut k2_index,
                WordRepresentation::Word32(),
            ) && (*(*this).matcher_).MatchConstantRightShift_Word32(
                V_Any::new_Word32(shift),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut k1_int,
            ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(k2_index), &raw mut k2)
            {
                k1 = k1_int as u32;
                if k1 <= CountLeadingZeros_u32_32(k2) && (k2 as usize).wrapping_shl(k1) <= u32::MAX as usize {
                    return optional_V_Word32::new_V_Word32_0(AssemblerOpInterface_d6e9::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(x),
                        ConstOrV_Word32_u32::new(k2.wrapping_shl(k1)),
                    ));
                }
            }
            // Select(x, true, false) => x
            let select: *const SelectOp = (*(*this).matcher_).TryCast_SelectOp(V_AnyOrNone::new_Word32(condition));
            if !select.is_null() {
                let mut left_val = Self::MatchBoolConstant(this, SelectOp::vtrue(select));
                let mut right_val = Self::MatchBoolConstant(this, SelectOp::vfalse(select));
                if left_val.to_bool() && right_val.to_bool() {
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut left_val)
                        == *optional_bool::__Cr_op_deref_978b4(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return optional_V_Word32::new_V_Word32_0(AssemblerOpInterface_d6e9::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_e067.base.base.base.base.base.base.base.base,
                            *optional_bool::__Cr_op_deref_978b4(&raw mut left_val) as i32,
                        ));
                    }
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut left_val) == false {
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
        if reduced { optional_V_Word32::new_V_Word32_ref_0(condition) } else { optional_V_Word32::new(nullopt) }
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn ReduceBranchCondition(
        this: *mut Self,
        mut condition: V_Word32,
        negated: *mut bool,
    ) -> optional_V_Word32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced: bool = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if (*(*this).matcher_).MatchEqual_Word32(V_Any::new_Word32(condition), &raw mut left, &raw mut right)
                && (*(*this).matcher_).MatchZero(V_Any::new_Word32(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if OperationMatcher::MatchWordSub_Word32(
                (*this).matcher_,
                V_Any::new_Word32(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::Word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface_af8c::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(left),
                    ConstOrV_Word32_u32::new_Word32(right),
                );
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V_Word32::new();
            let mut right = V_Word32::new();
            if (*(*this).matcher_).MatchEqual_Word32(V_Any::new_Word32(condition), &raw mut left, &raw mut right) {
                let mut x = V_Word32::new();
                let mut mask = V_Word32::new();
                let mut k1: u32 = 0;
                let mut k2: u32 = 0;
                if OperationMatcher::MatchBitwiseAnd_Word32(
                    (*this).matcher_,
                    V_Any::new_Word32(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::Word32(),
                ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(mask), &raw mut k1)
                    && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(right), &raw mut k2)
                    && k1 == k2
                    && IsPowerOfTwo_u32(k1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V_Word32::new();
            let mut k2_index = V_Word32::new();
            let mut x = V_Word32::new();
            let mut k1_int: i32 = 0;
            let mut k1: u32 = 0;
            let mut k2: u32 = 0;
            if OperationMatcher::MatchBitwiseAnd_Word32(
                (*this).matcher_,
                V_Any::new_Word32(condition),
                &raw mut shift,
                &raw mut k2_index,
                WordRepresentation::Word32(),
            ) && (*(*this).matcher_).MatchConstantRightShift_Word32(
                V_Any::new_Word32(shift),
                &raw mut x,
                WordRepresentation::Word32(),
                &raw mut k1_int,
            ) && (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(k2_index), &raw mut k2)
            {
                k1 = k1_int as u32;
                if k1 <= CountLeadingZeros_u32_32(k2) && (k2 as usize).wrapping_shl(k1) <= u32::MAX as usize {
                    return optional_V_Word32::new_V_Word32_0(AssemblerOpInterface_af8c::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(x),
                        ConstOrV_Word32_u32::new(k2.wrapping_shl(k1)),
                    ));
                }
            }
            // Select(x, true, false) => x
            let select: *const SelectOp = (*(*this).matcher_).TryCast_SelectOp(V_AnyOrNone::new_Word32(condition));
            if !select.is_null() {
                let mut left_val = Self::MatchBoolConstant(this, SelectOp::vtrue(select));
                let mut right_val = Self::MatchBoolConstant(this, SelectOp::vfalse(select));
                if left_val.to_bool() && right_val.to_bool() {
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut left_val)
                        == *optional_bool::__Cr_op_deref_978b4(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return optional_V_Word32::new_V_Word32_0(AssemblerOpInterface_af8c::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_161e.base.base.base.base.base.base.base,
                            *optional_bool::__Cr_op_deref_978b4(&raw mut left_val) as i32,
                        ));
                    }
                    if *optional_bool::__Cr_op_deref_978b4(&raw mut left_val) == false {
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
        if reduced { optional_V_Word32::new_V_Word32_ref_0(condition) } else { optional_V_Word32::new(nullopt) }
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn MatchBoolConstant(this: *mut Self, condition: V_Any) -> optional_bool {
        let mut value: u32 = 0;
        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(condition, &raw mut value) {
            return optional_bool::new_bool_0(value != 0);
        }
        optional_bool::new_nullopt_t(nullopt)
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn MatchBoolConstant(this: *mut Self, condition: V_Any) -> optional_bool {
        let mut value: u32 = 0;
        if (*(*this).matcher_).MatchIntegralWord32Constant_u32_ptr(condition, &raw mut value) {
            return optional_bool::new_bool_0(value != 0);
        }
        optional_bool::new_nullopt_t(nullopt)
    }
}

impl MachineOptimizationReducer_c419 {
    // Returns true if loading the map of an object with map {map} can be constant
    // folded and done at compile time or not. For instance, doing this for
    // strings is not safe, since the map of a string could change during a GC,
    // but doing this for a HeapNumber is always safe.
    #[inline]
    pub unsafe fn MapLoadCanBeConstantFolded(this: *mut Self, map: OptionalMapRef) -> bool {
        if !map.has_value() {
            return false;
        }
        if MapRef::IsJSObjectMap(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow()))
            && MapRef::is_stable(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow()))
        {
            CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies((*this).broker), map.op_deref());
            // For JS objects, this is only safe is the map is stable.
            return true;
        }
        if op_eq_InstanceType_5380(
            MapRef::instance_type(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow())),
            any_of_InstanceType_f14b::new(&BIG_INT_BASE_TYPE, &HEAP_NUMBER_TYPE, &ODDBALL_TYPE),
        ) {
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn MapLoadCanBeConstantFolded(this: *mut Self, map: OptionalMapRef) -> bool {
        if !map.has_value() {
            return false;
        }
        if MapRef::IsJSObjectMap(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow()))
            && MapRef::is_stable(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow()))
        {
            CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies((*this).broker), map.op_deref());
            // For JS objects, this is only safe is the map is stable.
            return true;
        }
        if op_eq_InstanceType_5380(
            MapRef::instance_type(OptionalMapRef_ArrowOperatorHelper::op_arrow(&mut map.op_arrow())),
            any_of_InstanceType_f14b::new(&BIG_INT_BASE_TYPE, &HEAP_NUMBER_TYPE, &ODDBALL_TYPE),
        ) {
            return true;
        }
        false
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn IsNegativePowerOfTwo(x: isize) -> bool {
        if x >= 0 {
            return false;
        }
        if x == isize::MIN {
            return true;
        }
        let x_abs: isize = x.wrapping_neg();
        (x_abs & x_abs.wrapping_sub(1)) == 0
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn IsNegativePowerOfTwo(x: isize) -> bool {
        if x >= 0 {
            return false;
        }
        if x == isize::MIN {
            return true;
        }
        let x_abs: isize = x.wrapping_neg();
        (x_abs & x_abs.wrapping_sub(1)) == 0
    }
}

impl MachineOptimizationReducer_c419 {
    #[inline]
    pub unsafe fn CountLeadingSignBits(c: isize, rep: WordRepresentation) -> u16 {
        CountLeadingSignBits_isize(c).wrapping_sub(64i32.wrapping_sub(rep.base.base.bit_width() as i32) as u32) as u16
    }
}

impl MachineOptimizationReducer_9b84 {
    #[inline]
    pub unsafe fn CountLeadingSignBits(c: isize, rep: WordRepresentation) -> u16 {
        CountLeadingSignBits_isize(c).wrapping_sub(64i32.wrapping_sub(rep.base.base.bit_width() as i32) as u32) as u16
    }
}

impl MachineOptimizationReducer_c419 {
    // TODO(victorgomes): This also applies to JS. The bit patterns for `the_hole`
    // and `undefined` are signalling NaNs. Optimizing away an arithmetic
    // operation skips NaN quieting, allowing these sentinel bit patterns to
    // survive and be misinterpreted when stored in a FixedDoubleArray. This
    // could be re-enabled if we prove that the node does not flow into a
    // FixedDoubleArray store, or if we emit a silencing instead.
    pub const signalling_nan_possible: bool = true;
}

impl MachineOptimizationReducer_9b84 {
    pub const signalling_nan_possible: bool = true;
}
