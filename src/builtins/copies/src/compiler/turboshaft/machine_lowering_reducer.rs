// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::include::v8_internal::{Is64, SmiValuesAre32Bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::lib::tuple::{__Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{BitField_u32_8_24, base_kShift_185f4, base_kShift_20d63};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_b1995};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_818f6;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{
    AllocationType, UnicodeEncoding, allocation_type, branch_hint, kHoleNanUpper32, kMaxSafeInteger, kObjectAlignment,
    kTaggedAligned, kUndefinedNanUpper32, unicode_encoding,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::code_assembler::CodeAssembler_MessageWithSourceLocation;
use crate::src::compiler::globals::{
    CheckForMinusZeroMode, check_for_minus_zero_mode, kMinusZeroBits, kMinusZeroHiBits, kMinusZeroLoBits,
};
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, ConditionWithHint,
    EmitProjectionReducer_5904, GraphEmitter_b11c, Label_Number, Label_Union_HeapNumber_Undefined, ReducerBase,
    Uninitialized, kUnknown, turboshaft_Label_12b82, turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, Float, FloatWithBits,
    OptionalOpIndex, OptionalV, UntaggedUnion, V, V_Number, V_Union_HeapNumber_Undefined, V_Untagged, Word,
    WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducer_AllocateBigInt_zero_bitfield,
};
use crate::src::compiler::turboshaft::operations::{
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, FloatUnaryOp,
    FloatUnaryOp_Kind, NumericKind, convert_untagged_to_js_primitive_op_input_interpretation,
    convert_untagged_to_js_primitive_op_js_primitive_kind, float_unary_op_kind, numeric_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::{kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::tuple::{
    get_1_bool_821b, get_1_bool_V_BigInt, get_1_bool_V_Boolean, get_1_bool_V_Float64, get_1_bool_V_Number,
    get_1_bool_V_String_, get_1_bool_V_Word32,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::objects::union::{JSPrimitive, internal_Union_e13b5};
use crate::src::roots::roots::root_index;

impl MachineLoweringReducer<VariableReducer<EmitProjectionReducer_5904>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_87a94(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_ctor_5510a(
            this as *mut VariableReducer<EmitProjectionReducer_5904>,
        );
        (*this).isolate_ = PipelineData::isolate(Assembler_e670::data(Self::Asm::<Assembler_e670>(this)));
        (*this).factory_ = if !(*this).isolate_.is_null() {
            Isolate::factory((*this).isolate_)
        } else {
            std::ptr::null_mut::<Factory>()
        };
        (*this).broker_ = PipelineData::broker(Assembler_e670::data(Self::Asm::<Assembler_e670>(this)));
        (*this).undetectable_objects_protector_ = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_6dd4f(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_5904>::turboshaft_dtor_0502f(
            this as *mut VariableReducer<EmitProjectionReducer_5904>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatIs_V_Float_NumericKind_FloatRepresentation_e422b(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<WordWithBits<32>> {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
            match kind {
                numeric_kind::kFinite => {
                    let value_f32 = V::<FloatWithBits<32>>::Cast_T::<Float>(value);
                    let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_fdecf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::new_Float32(value_f32), ConstOrV_Float32_f32::new_Float32(value_f32));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_9b823(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::new_Float32(diff), ConstOrV_Float32_f32::new_Float32(diff));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        let value_f64 = V::<FloatWithBits<64>>::Cast_T::<Float>(value);
        match kind {
            numeric_kind::kFloat64Hole => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(kHoleNanUpper32))));
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts);
                return *result;
            }
            numeric_kind::kFloat64Undefined => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_2 = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(kUndefinedNanUpper32))));
                let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_2);
                return *result;
            }
            numeric_kind::kFloat64UndefinedOrHole => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_3 = rt::guard(done);
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(hi), ConstOrV_Word32_u32::new(kUndefinedNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(hi), ConstOrV_Word32_u32::new(kHoleNanUpper32))));
                let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_3);
                return *result;
            }
            numeric_kind::kFinite => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new_Float64(diff));
            }
            numeric_kind::kInteger => {
                let trunc = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_ba4bd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(trunc));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new(0.0));
            }
            numeric_kind::kSafeInteger => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_4 = rt::guard(done);
                let trunc = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_ba4bd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(trunc));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_ccf7f(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(diff), ConstOrV_Float64_f64::new(0.0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                let in_range = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Abs_ConstOrV_Float64_f64_dbd08(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(trunc))), ConstOrV_Float64_f64::new(kMaxSafeInteger));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(in_range));
                let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_4);
                return *result;
            }
            numeric_kind::kInt32 => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_5 = rt::guard(done);
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_fbf53(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_ccf7f(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0ff3d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_5);
                return *result;
            }
            numeric_kind::kSmi => {
                rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_6 = rt::guard(done);
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_fbf53(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_ccf7f(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0ff3d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7b9d1(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new_Word32(v32));
                let overflow = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Word32Pair_4349_dff07::<1>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, add);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_9f8c8(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(overflow, branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(1));
                let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Word32(&raw mut parts_6);
                return *result;
            }
            numeric_kind::kMinusZero => {
                if Is64() {
                    let value64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_8fd63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f6412(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(value64), ConstOrV_Word64_usize::new(kMinusZeroBits as usize));
                } else {
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
                    turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_MachineLoweringReducer_43c5_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done_7 = rt::guard(done);
                    let value_lo = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractLowWord32_ConstOrV_Float64_f64_c381a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Word32_ConditionWithHint_Label_Word32_ref_tuple_ConstO_ccf7f(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_lo), ConstOrV_Word32_u32::new(kMinusZeroLoBits as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_i32_0_i32_ref_617_e0aeb(0));
                    let value_hi = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__8ceb4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::new_V_Word32_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value_hi), ConstOrV_Word32_u32::new(kMinusZeroHiBits as u32))));
                    let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_954fd(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word32(&raw mut parts_7);
                    return *result;
                }
            }
            numeric_kind::kNaN => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value_f64), ConstOrV_Float64_f64::new_Float64(value_f64));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(diff), ConstOrV_Word32_u32::new(0));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_85301(
        this: *mut Self,
        input: V_Untagged,
        kind: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt => {
                let input_w64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                rt::local!(done, turboshaft_Label_6dde7<BigInt>);
                turboshaft_Label_6dde7::<BigInt>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done = rt::guard(done);
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<BigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f6412(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_fb91d(this, V::<WordWithBits<32>>::Invalid(), V::<WordWithBits<64>>::Invalid())));
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5f07(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(BitField_u32_8_24::base_encode_u32_83011::<{ BitField_u32_8_24::base_kMax_8e25a }, { base_kShift_20d63 }>(1)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_24daf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_8df89(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word32_u32::new((63 - base_kShift_185f4) as u32))))));
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_6bf11(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word32_u32::new(63));
                    let absolute_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ddcdc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_fd6fe(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new_Word64(sign_mask))), ConstOrV_Word64_usize::new_Word64(sign_mask));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<BigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_fb91d(this, bitfield, absolute_value)));
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<BigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<BigInt>>::__Cr_new_T_617_7c417(Self::turboshaft_AllocateBigInt_V_Word32_V_Word64_fb91d(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Constant_u32_f49df(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, bitfield), input_w64)));
                }
                let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_BigInt_Label_BigInt_ref_SourceLocation_5684_c2f75(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_BigInt(&raw mut parts);
                return V::<JSPrimitive>::new_T::<BigInt>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word32().base) {
                    let input_w32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        if SmiValuesAre32Bits() {
                            return V::<JSPrimitive>::new_T::<Smi>(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_b11c>,
                            >::turboshaft_TagSmi_ConstOrV_Word32_u32_e3eac(
                                &raw mut (*Self::Asm::<Assembler_e670>(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(input_w32),
                            ));
                        }
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        rt::local!(overflow, turboshaft_Label_12b82);
                        turboshaft_Label_12b82::ctor_af04(overflow, this, kUnknown, SourceLocation::CurrentIfDebug());
                        let _overflow = rt::guard(overflow);
                        Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_8698a(
                            this, input_w32, overflow, done,
                        );
                        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, overflow, SourceLocation::CurrentIfDebug());
                        let is_bound_979 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
                        if *is_bound_979 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32)))));
                        }
                        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_3);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8f00(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new(Smi::kMaxValue as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_e3eac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_21890(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32)))));
                        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_4);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    }
                } else if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word64().base) {
                    let input_w64 = V::<WordWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        rt::local!(outside_smi_range, turboshaft_Label_12b82);
                        turboshaft_Label_12b82::ctor_af04(
                            outside_smi_range,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _outside_smi_range = rt::guard(outside_smi_range);
                        let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_24daf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64));
                        let v64 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_68827(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_4f031(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f6412(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(v64), ConstOrV_Word64_usize::new_Word64(input_w64)), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                        Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_8698a(
                            this,
                            v32,
                            outside_smi_range,
                            done,
                        );
                        let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, outside_smi_range, SourceLocation::CurrentIfDebug());
                        let is_bound_1016 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_5);
                        if *is_bound_1016 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_e2e17(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64)))));
                        }
                        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_6);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::local!(done, Label_Number);
                        Label_Number::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_5 = rt::guard(done);
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7e5b(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64), ConstOrV_Word64_usize::new(Smi::kMaxValue as usize)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_e3eac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_24daf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64))))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_e2e17(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(input_w64)))));
                        let mut parts_7 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Number(&raw mut parts_7);
                        return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                    }
                } else {
                    let input_f64 = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                    rt::local!(done, Label_Number);
                    Label_Number::ctor_MachineLoweringReducer_43c5_ptr(
                        done,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _done_6 = rt::guard(done);
                    rt::local!(outside_smi_range, turboshaft_Label_12b82);
                    turboshaft_Label_12b82::ctor_af04(
                        outside_smi_range,
                        this,
                        kUnknown,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let _outside_smi_range_2 = rt::guard(outside_smi_range);
                    let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_fbf53(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_4f031(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32)))), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                    if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(v32), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e4eac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0ff3d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), outside_smi_range, rt::zeroed!(__Cr_tuple_ae173));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                    Self::turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_8698a(
                        this,
                        v32,
                        outside_smi_range,
                        done,
                    );
                    let mut parts_8 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_54730(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, outside_smi_range, SourceLocation::CurrentIfDebug());
                    let is_bound_1062 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_8);
                    if *is_bound_1062 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<Smi, HeapNumber>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, input_f64)));
                    }
                    let mut parts_9 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Number_Label_Number_ref_SourceLocation_5684_4f3e5(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Number(&raw mut parts_9);
                    return V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(*result);
                }
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber => {
                let f64_input: V<FloatWithBits<64>> = if op_eq_MaybeRegisterRepresentation(
                    input_rep.base,
                    RegisterRepresentation::Word32().base,
                ) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_214d9(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input)))
                } else {
                    V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input)
                };
                return V::<JSPrimitive>::new_T::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(
                    this, f64_input,
                ));
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined => {
                let input_f64 = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                rt::local!(done, Label_Union_HeapNumber_Undefined);
                Label_Union_HeapNumber_Undefined::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_7 = rt::guard(done);
                rt::local!(allocate_heap_number, turboshaft_Label_12b82);
                turboshaft_Label_12b82::ctor_af04(
                    allocate_heap_number,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _allocate_heap_number = rt::guard(allocate_heap_number);
                // First check whether {input} is a NaN at all...
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64IsNaN_V_Float64_02f1e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, input_f64), branch_hint::kFalse), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {input} is a NaN, perform the expensive signaling
                            // NaN bit check. See http://crbug.com/v8/8264 for details.
                            let mut need_hole_check = false;
                            let mut need_undefined_check = false;
                            match input_interpretation {
                                convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrHole => {
                                    need_hole_check = true;
                                }
                                convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole
                                | convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefined => {
                                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole {
                                        need_hole_check = true;
                                    }
                                    need_undefined_check = true;
                                }
                                _ => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                            }
                            let mut high_word = OptionalV::<WordWithBits<32>>::new();
                            if need_hole_check {
                                high_word = OptionalV::<WordWithBits<32>>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64)));
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high_word.value()), ConstOrV_Word32_u32::new(kHoleNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_HeapConstant_T_2471_8f0c7::<Undefined>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>))));
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<WordWithBits<32>>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_982cb(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64)));
                                }
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2c19d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high_word.value()), ConstOrV_Word32_u32::new(kUndefinedNanUpper32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_HeapConstant_T_2471_8f0c7::<Undefined>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139((*this).factory_ as *mut FactoryBase<Factory>))));
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<internal_Union_e13b5<HeapNumber, Undefined>>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V_Union_HeapNumber_Undefined>::__Cr_new_T_617_128eb::<HeapNumber>(Self::turboshaft_AllocateHeapNumber_V_Float64_9763b(this, input_f64)));
                let mut parts_10 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Union_HeapNumber_Undefined_Label_Union_HeapNumber_Undefined_ref_SourceLoca_5b75d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_821b(&raw mut parts_10);
                return V::<JSPrimitive>::new_T::<internal_Union_e13b5<HeapNumber, Undefined>>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                return V::<JSPrimitive>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_TagSmi_ConstOrV_Word32_u32_e3eac(
                        &raw mut (*Self::Asm::<Assembler_e670>(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(
                            input,
                        )),
                    ),
                );
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean => {
                rt::local!(done, turboshaft_Label_6dde7<Boolean>);
                turboshaft_Label_6dde7::<Boolean>::ctor_MachineLoweringReducer_43c5_ptr(
                    done,
                    this,
                    kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_8 = rt::guard(done);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<Boolean>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_HeapConstant_T_2471_8f0c7::<True>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_true_value_175bd((*this).factory_ as *mut FactoryBase<Factory>))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<Boolean>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Boolean>>::__Cr_new_T_617_128eb::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_HeapConstant_T_2471_8f0c7::<False>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_false_value_4ebcb((*this).factory_ as *mut FactoryBase<Factory>))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut parts_11 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Boolean_Label_Boolean_ref_SourceLocation_5684_14bde(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                let result = get_1_bool_V_Boolean(&raw mut parts_11);
                return V::<JSPrimitive>::new_T::<Boolean>(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {
                let input_w32 = V::<WordWithBits<32>>::Cast_T::<UntaggedUnion<Word, Float>>(input);
                match input_interpretation {
                    convert_untagged_to_js_primitive_op_input_interpretation::kCharCode => return V::<JSPrimitive>::new_T::<String_>(Self::turboshaft_StringFromSingleCharCode_V_Word32_d1634(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a4282(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input_w32), ConstOrV_Word32_u32::new(0xFFFF)))),
                    convert_untagged_to_js_primitive_op_input_interpretation::kCodePoint => return V::<JSPrimitive>::new_T::<String_>(Self::turboshaft_StringFromSingleCodePoint_V_Word32_UnicodeEncoding_94abe(this, input_w32, unicode_encoding::UTF32)),
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_0d392(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        'no_change: {
            match kind {
                float_unary_op_kind::kRoundUp
                | float_unary_op_kind::kRoundDown
                | float_unary_op_kind::kRoundTiesEven
                | float_unary_op_kind::kRoundToZero => {
                    // TODO(14108): Implement for Float32.
                    if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
                        break 'no_change;
                    }
                    let input_f64 = V::<FloatWithBits<64>>::Cast_T::<Float>(input);
                    if FloatUnaryOp::IsSupported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Constant_f64_c3de2(
                            &raw mut (*Self::Asm::<Assembler_e670>(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            4503599627370496.0E0,
                        );
                    let minus_two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Constant_f64_c3de2(
                            &raw mut (*Self::Asm::<Assembler_e670>(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            -4503599627370496.0E0,
                        );
                    if kind == float_unary_op_kind::kRoundUp {
                        // General case for ceil.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if temp1 < input then
                        //         temp1 + 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp1 < temp2 then -0 - (temp2 - 1) else -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_a1f42(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_b11c>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        AssemblerOpInterface_ControlFlowHelper_IfState<
                                                            ReducerBase<GraphEmitter_b11c>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                                            let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_a1f42(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(temp2)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_2b799(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundDown {
                        // General case for floor.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp2 < temp1 then
                        //           -1 - temp2
                        //         else
                        //           -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_a1f42(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_b11c>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        AssemblerOpInterface_ControlFlowHelper_IfState<
                                                            ReducerBase<GraphEmitter_b11c>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                                            let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_a1f42(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-1.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_2b799(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_2);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundTiesEven {
                        // Generate case for round ties to even:
                        //
                        //   let value = floor(input) in
                        //   let temp1 = input - value in
                        //   if temp1 < 0.5 then
                        //     value
                        //   else if 0.5 < temp1 then
                        //     value + 1.0
                        //   else
                        //     let temp2 = value % 2.0 in
                        //     if temp2 == 0.0 then
                        //       value
                        //     else
                        //       value + 1.0

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64RoundDown_ConstOrV_Float64_f64_630e0(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64));
                        let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(0.5)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.5), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(1.0))));
                        let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Mod_ConstOrV_Float64_f64_ConstOrV_Float64_f64_3f12e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(2.0));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(0.0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(value), ConstOrV_Float64_f64::new(1.0))));
                        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_2b799(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_3);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    } else if kind == float_unary_op_kind::kRoundToZero {
                        // General case for trunc.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //        input
                        //     if input <= -2^52 then
                        //       input
                        //     else
                        //       let temp1 = -0 - input in
                        //       let temp2 = (2^52 + temp1) - 2^52 in
                        //       if temp1 < temp2 then
                        //          -0 - (temp2 - 1)
                        //       else
                        //          -0 - temp2

                        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
                        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_MachineLoweringReducer_43c5_ptr(
                            done,
                            this,
                            kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(0.0), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kNone), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(input_f64))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new(1.0))));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(temp1));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_06e13(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new(0.0)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_72f96(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bc55a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(input_f64), ConstOrV_Float64_f64::new_Float64(minus_two_52)), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(input_f64));
                                    let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_df86a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(two_52), ConstOrV_Float64_f64::new_Float64(temp1))), ConstOrV_Float64_f64::new_Float64(two_52));
                                    {
                                        let mut state = rt::room!(
                                            AssemblerOpInterface_ControlFlowHelper_IfState<
                                                ReducerBase<GraphEmitter_b11c>,
                                            >
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a2977(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(temp2)), branch_hint::kNone), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(1.0))))));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_aed8d(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a9a63(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_2b799(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                        let result = get_1_bool_V_Float64(&raw mut parts_4);
                        return V::<Float>::new_T::<FloatWithBits<64>>(*result);
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        V::<Float>::new_OpIndex(UniformReducerAdapter_7556::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_839fd(this as *mut UniformReducerAdapter_7556, input, kind, rep))
    }

    #[inline]
    pub unsafe fn turboshaft_StringFromSingleCharCode_V_Word32_d1634(
        this: *mut Self,
        code: V<WordWithBits<32>>,
    ) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_MachineLoweringReducer_43c5_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the {code} is a one byte character.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_b11c>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_001e4(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_cec25(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e8f00(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(code), ConstOrV_Word32_u32::new(String_::kMaxOneByteCharCode as u32)), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Load the string for the {code} directly from the roots table.
                    let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_82d7e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, code);
                    let entry = V::<String_>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_579e6(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_LoadRootRegister_297a1(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base), OptionalOpIndex::new_OpIndex(index.base), IsolateData::root_slot_offset(root_index::kFirstSingleCharacterString), MemoryRepresentation::UncompressedTaggedPointer()));
                    // Use the {entry} from the {table}.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<String_>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(entry));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_796cc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let mut string = Self::turboshaft_AllocateSeqTwoByteString_u32_AllocationType_c840c(
                        this,
                        1,
                        allocation_type::kYoung,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::InitializeElement_SeqTwoByteString_Word32(
                        &raw mut (*Self::Asm::<Assembler_e670>(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut string,
                        &AccessBuilderTS::ForSeqTwoByteStringCharacter(),
                        ConstOrV_Word64_usize::new(0),
                        code,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<String_>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_128eb::<SeqTwoByteString>(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::FinishInitialization::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut string)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_e4fbf(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_ede3a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_StringFromSingleCodePoint_V_Word32_UnicodeEncoding_94abe(
        this: *mut Self,
        codepoint: V<WordWithBits<32>>,
        encoding: UnicodeEncoding,
    ) -> V<String_> {
        rt::local!(done, turboshaft_Label_6dde7<String_>);
        turboshaft_Label_6dde7::<String_>::ctor_MachineLoweringReducer_43c5_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the input is a single code unit.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_7fcaf::<String_>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_77ec7(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(0x10000)), branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_7c417(Self::turboshaft_StringFromSingleCharCode_V_Word32_d1634(this, codepoint)));
        let mut code = V::<WordWithBits<32>>::new();
        match encoding {
            unicode_encoding::UTF16 => {
                code = codepoint;
            }
            unicode_encoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Constant_i32_19092(
                        &raw mut (*Self::Asm::<Assembler_e670>(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0xD800 - (0x10000 >> 10),
                    );
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_95e8e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d324e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(10))), ConstOrV_Word32_u32::new_Word32(lead_offset));
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_95e8e(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a4282(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(codepoint), ConstOrV_Word32_u32::new(0x3FF))), ConstOrV_Word32_u32::new(0xDC00));
                code = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5f07(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_073fe(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(trail), ConstOrV_Word32_u32::new(16))), ConstOrV_Word32_u32::new_Word32(lead));
            }
            _ => {}
        }
        let mut string =
            Self::turboshaft_AllocateSeqTwoByteString_u32_AllocationType_c840c(this, 2, allocation_type::kYoung);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::ForSeqTwoByteStringCharacter();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::InitializeElement_SeqTwoByteString_Word32(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut string,
            &raw const access,
            ConstOrV_Word64_usize::new(0),
            code,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<
            String_,
        >(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<String_>>::__Cr_new_T_617_128eb::<SeqTwoByteString>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_b11c>,
            >::FinishInitialization::<
                SeqTwoByteString,
            >(
                &raw mut (*Self::Asm::<Assembler_e670>(this))
                    .base_NumberBuiltinsReducer_5626
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut string,
            )),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Bind_Label_String__Label_String__ref_SourceLocation_5684_ede3a(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateSeqTwoByteString_u32_AllocationType_c840c(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized<SeqTwoByteString> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_CodeComment_MessageWithSourceLocation_4759_8b060(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, CodeAssembler_MessageWithSourceLocation::new(c"AllocateSeqTwoByteString".as_ptr(), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_818f6.p() })));
        // Allocate a new string object.
        let mut string = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_dd311::<SeqTwoByteString>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(SeqTwoByteString::SizeFor(length as i32) as usize), type_, kTaggedAligned);
        // Set padding to 0.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Initialize_SeqTwoByteString_Uninitialized_SeqTwoByteString_ref_OpIndex_Memo_ed198(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut string, AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Constant_i32_19092(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::Uint32(), kNoWriteBarrier, SeqTwoByteString::SizeFor(length as i32).wrapping_sub(kObjectAlignment as i32));
        // Initialize remaining fields.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::InitializeField_SeqTwoByteString_Object_Map(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut string,
            &AccessBuilderTS::ForMap(kMapWriteBarrier),
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_SeqTwoByteStringMapConstant_da394(
                &raw mut (*Self::Asm::<Assembler_e670>(this))
                    .base_NumberBuiltinsReducer_5626
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::InitializeField_Uninitialized_SeqTwoByteString_ref::<
            String_,
        >(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut string,
            &AccessBuilderTS::ForStringLength(),
            ConstOrV_Word32_u32::new(length),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::InitializeField_Uninitialized_SeqTwoByteString_ref::<
            Name,
        >(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut string,
            &AccessBuilderTS::ForNameRawHashField(),
            ConstOrV_Word32_u32::new(Name::kEmptyHashField as u32),
        );
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    /// Pass {bitfield} = {digit} = OpIndex::Invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn turboshaft_AllocateBigInt_V_Word32_V_Word64_fb91d(
        this: *mut Self,
        bitfield: V<WordWithBits<32>>,
        digit: V<WordWithBits<64>>,
    ) -> V<BigInt> {
        if Assembler_e670::generating_unreachable_operations(Self::Asm::<Assembler_e670>(this)) {
            return V::<BigInt>::Invalid();
        }
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_HeapConstant_T_2471_8f0c7::<Map>(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            FactoryBase::<Factory>::internal_bigint_map_37d76((*this).factory_ as *mut FactoryBase<Factory>),
        );
        let mut bigint = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_dd311::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_IntPtrConstant_isize_0eabc(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, BigInt::SizeFor(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize)), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_9a91b::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(map));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_9a91b::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForBigIntBitfield(), V::<Any>::new_T::<WordWithBits<32>>(if bitfield.base.valid() { bitfield } else { AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Word32Constant_u32_f49df(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, MachineLoweringReducer_AllocateBigInt_zero_bitfield) }));
        if digit.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_9a91b::<FreshlyAllocatedBigInt>(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, &raw mut bigint, &AccessBuilder::ForBigIntLeastSignificantDigit64(), V::<Any>::new_T::<WordWithBits<64>>(digit));
        }
        V::<BigInt>::Cast_T::<FreshlyAllocatedBigInt>(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::FinishInitialization::<FreshlyAllocatedBigInt>(
                &raw mut (*Self::Asm::<Assembler_e670>(this))
                    .base_NumberBuiltinsReducer_5626
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut bigint,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TagSmiOrOverflow_V_Word32_Label_ptr_Label_Number_ptr_8698a(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        overflow: *mut turboshaft_Label_12b82,
        done: *mut Label_Number,
    ) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7b9d1(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(input), ConstOrV_Word32_u32::new_Word32(input));
        let check =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Word32Pair_4349_dff07::<1>(
                &raw mut (*Self::Asm::<Assembler_e670>(this))
                    .base_NumberBuiltinsReducer_5626
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                add,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e4eac(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(check, branch_hint::kFalse), overflow, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_98d1d::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            &raw mut (*Self::Asm::<Assembler_e670>(this))
                .base_NumberBuiltinsReducer_5626
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V_Number>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_b11c>,
            >::turboshaft_BitcastWord32ToSmi_V_Word32_65567(
                &raw mut (*Self::Asm::<Assembler_e670>(this))
                    .base_NumberBuiltinsReducer_5626
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_Projection_V_Word32Pair_4349_dff07::<
                    0,
                >(
                    &raw mut (*Self::Asm::<Assembler_e670>(this))
                        .base_NumberBuiltinsReducer_5626
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    add,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateHeapNumber_V_Float64_9763b(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<HeapNumber> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_AllocateHeapNumberWithValue_V_Float64_Factory_ptr_698de(&raw mut (*Self::Asm::<Assembler_e670>(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, value, (*this).factory_)
    }
}
