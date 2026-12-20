// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::include::v8_internal::{Is64, SmiValuesAre32Bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::lib::tuple::tuple;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_u32_8_24};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_818f6;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_4a7d, AssemblerOpInterface_4a7d_ControlFlowHelper_IfState, Assembler_e670,
};
use crate::src::builtins::copies::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_9797;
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
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    ConditionWithHint, Label, LabelBase_0, LabelBase_0_BigInt, LabelBase_0_Boolean, LabelBase_0_Float64,
    LabelBase_0_Number, LabelBase_0_String_, LabelBase_0_Union_HeapNumber_Undefined, LabelBase_0_Word32, Label_BigInt,
    Label_Boolean, Label_Float64, Label_Number, Label_String_, Label_Union_HeapNumber_Undefined, Label_Word32,
    SuppressUnusedWarning, Uninitialized_SeqTwoByteString,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OptionalOpIndex,
    OptionalV_Word32, V_Any, V_BigInt, V_Boolean, V_Float, V_Float32, V_Float64, V_HeapNumber, V_JSPrimitive, V_Number,
    V_String_, V_Union_HeapNumber_Undefined, V_Untagged, V_Word32, V_Word64,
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
use crate::src::compiler::write_barrier_kind::{kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::base::logging::CmpEQImpl_a0ad;
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_62c0, get_0_bool_V_BigInt, get_0_bool_V_Boolean, get_0_bool_V_Float64,
    get_0_bool_V_Number, get_0_bool_V_String_, get_0_bool_V_Word32, get_1_bool_821b, get_1_bool_V_BigInt,
    get_1_bool_V_Boolean, get_1_bool_V_Float64, get_1_bool_V_Number, get_1_bool_V_String_, get_1_bool_V_Word32,
    tuple_ConstOrV_Float64_f64, tuple_ConstOrV_Word32_u32, tuple_V_BigInt, tuple_V_Boolean, tuple_V_Number,
    tuple_V_String_, tuple_V_Union_HeapNumber_Undefined,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::name::Name;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::roots::roots::root_index;

// MachineLoweringReducer, formerly known as EffectControlLinearizer, lowers
// simplified operations to machine operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringReducer_43c5 {
    pub base: VariableReducer_9797,
    pub isolate_: *mut Isolate,
    pub factory_: *mut Factory,
    pub broker_: *mut JSHeapBroker,
    pub undetectable_objects_protector_: optional_bool,
}

impl MachineLoweringReducer_43c5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VariableReducer_9797::ctor(this as *mut VariableReducer_9797);
        (*this).isolate_ = PipelineData::isolate(Assembler_e670::data(Self::Asm(this)));
        (*this).factory_ = if !(*this).isolate_.is_null() {
            Isolate::factory((*this).isolate_)
        } else {
            std::ptr::null_mut::<Factory>()
        };
        (*this).broker_ = PipelineData::broker(Assembler_e670::data(Self::Asm(this)));
        (*this).undetectable_objects_protector_ = optional_bool::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VariableReducer_9797::dtor(this as *mut VariableReducer_9797); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_e670 { (this as *mut u8).sub(32) as *mut Assembler_e670 }

    #[inline]
    pub unsafe fn ReduceFloatIs(
        this: *mut Self,
        value: V_Float,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V_Word32 {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
            match kind {
                numeric_kind::kFinite => {
                    let value_f32 = V_Float32::Cast_Float(value);
                    let diff = AssemblerOpInterface_4a7d::Float32Sub(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float32_f32::new_Float32(value_f32),
                        ConstOrV_Float32_f32::new_Float32(value_f32),
                    );
                    return AssemblerOpInterface_4a7d::Float32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float32_f32::new_Float32(diff),
                        ConstOrV_Float32_f32::new_Float32(diff),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        let value_f64 = V_Float64::Cast_Float(value);
        match kind {
            numeric_kind::kFloat64Hole => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                        ),
                        branch_hint::kTrue,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                        )),
                        ConstOrV_Word32_u32::new(kHoleNanUpper32),
                    )),
                );
                let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_721: *mut bool = get_0_bool_V_Word32(&raw mut parts);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts);
                return *result;
            }
            numeric_kind::kFloat64Undefined => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_2 = rt::guard(done);
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                        ),
                        branch_hint::kTrue,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                        )),
                        ConstOrV_Word32_u32::new(kUndefinedNanUpper32),
                    )),
                );
                let mut parts_2 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_733: *mut bool = get_0_bool_V_Word32(&raw mut parts_2);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_2);
                return *result;
            }
            numeric_kind::kFloat64UndefinedOrHole => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_3 = rt::guard(done);
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                        ),
                        branch_hint::kTrue,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Word32Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(hi),
                            ConstOrV_Word32_u32::new(kUndefinedNanUpper32),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::Word32Equal(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(hi),
                        ConstOrV_Word32_u32::new(kHoleNanUpper32),
                    )),
                );
                let mut parts_3 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_745: *mut bool = get_0_bool_V_Word32(&raw mut parts_3);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_3);
                return *result;
            }
            numeric_kind::kFinite => {
                let diff = AssemblerOpInterface_4a7d::Float64Sub(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                return AssemblerOpInterface_4a7d::Float64Equal(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(diff),
                    ConstOrV_Float64_f64::new_Float64(diff),
                );
            }
            numeric_kind::kInteger => {
                let trunc = AssemblerOpInterface_4a7d::Float64RoundToZero(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                let diff = AssemblerOpInterface_4a7d::Float64Sub(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                    ConstOrV_Float64_f64::new_Float64(trunc),
                );
                return AssemblerOpInterface_4a7d::Float64Equal(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(diff),
                    ConstOrV_Float64_f64::new(0.0),
                );
            }
            numeric_kind::kSafeInteger => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_4 = rt::guard(done);
                let trunc = AssemblerOpInterface_4a7d::Float64RoundToZero(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                let diff = AssemblerOpInterface_4a7d::Float64Sub(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                    ConstOrV_Float64_f64::new_Float64(trunc),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(diff),
                            ConstOrV_Float64_f64::new(0.0),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                let in_range = AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Abs(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float64_f64::new_Float64(trunc),
                    )),
                    ConstOrV_Float64_f64::new(kMaxSafeInteger),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_V_Word32_ref_0(in_range),
                );
                let mut parts_4 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_767: *mut bool = get_0_bool_V_Word32(&raw mut parts_4);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_4);
                return *result;
            }
            numeric_kind::kInt32 => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_5 = rt::guard(done);
                let v32 = AssemblerOpInterface_4a7d::TruncateFloat64ToInt32OverflowUndefined(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                            ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::ChangeInt32ToFloat64(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(v32),
                            )),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::Word32Equal(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word32_u32::new_Word32(v32),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::Int32LessThan(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word32_u32::new_Word32(
                                            AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(value_f64),
                                            ),
                                        ),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kNone,
                                ),
                                done,
                                &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                let mut parts_5 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_782: *mut bool = get_0_bool_V_Word32(&raw mut parts_5);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_5);
                return *result;
            }
            numeric_kind::kSmi => {
                rt::large!(done, Label_Word32);
                Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_6 = rt::guard(done);
                let v32 = AssemblerOpInterface_4a7d::TruncateFloat64ToInt32OverflowUndefined(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Float64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value_f64),
                            ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::ChangeInt32ToFloat64(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(v32),
                            )),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::Word32Equal(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word32_u32::new_Word32(v32),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::Int32LessThan(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word32_u32::new_Word32(
                                            AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(value_f64),
                                            ),
                                        ),
                                        ConstOrV_Word32_u32::new(0),
                                    ),
                                    branch_hint::kNone,
                                ),
                                done,
                                &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                let add = AssemblerOpInterface_4a7d::Int32AddCheckOverflow(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(v32),
                    ConstOrV_Word32_u32::new_Word32(v32),
                );
                let overflow = AssemblerOpInterface_4a7d::Projection_1_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    add,
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(overflow, branch_hint::kNone),
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                );
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_ConstOrV_Word32_u32::new_i32_0(1),
                );
                let mut parts_6 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_805: *mut bool = get_0_bool_V_Word32(&raw mut parts_6);
                let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_6);
                return *result;
            }
            numeric_kind::kMinusZero => {
                if Is64() {
                    let value64 = AssemblerOpInterface_4a7d::BitcastFloat64ToWord64(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float64_f64::new_Float64(value_f64),
                    );
                    return AssemblerOpInterface_4a7d::Word64Equal(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_Word64(value64),
                        ConstOrV_Word64_usize::new(kMinusZeroBits as usize),
                    );
                } else {
                    rt::large!(done, Label_Word32);
                    Label_Word32::ctor_c7e7(done, this, LabelBase_0_Word32::kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_7 = rt::guard(done);
                    let value_lo = AssemblerOpInterface_4a7d::Float64ExtractLowWord32(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float64_f64::new_Float64(value_f64),
                    );
                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Word32(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_4a7d::Word32Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(value_lo),
                                ConstOrV_Word32_u32::new(kMinusZeroLoBits as u32),
                            ),
                            branch_hint::kNone,
                        ),
                        done,
                        &tuple_ConstOrV_Word32_u32::new_i32_0(0),
                    );
                    let value_hi = AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float64_f64::new_Float64(value_f64),
                    );
                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Word32(
                        &raw mut (*Self::Asm(this))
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
                        &tuple_ConstOrV_Word32_u32::new_V_Word32_0(AssemblerOpInterface_4a7d::Word32Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(value_hi),
                            ConstOrV_Word32_u32::new(kMinusZeroHiBits as u32),
                        )),
                    );
                    let mut parts_7 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Word32(
                        &raw mut (*Self::Asm(this))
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
                        SourceLocation::CurrentIfDebug(),
                    );
                    let is_bound_819: *mut bool = get_0_bool_V_Word32(&raw mut parts_7);
                    let result: *mut V_Word32 = get_1_bool_V_Word32(&raw mut parts_7);
                    return *result;
                }
            }
            numeric_kind::kNaN => {
                let diff = AssemblerOpInterface_4a7d::Float64Equal(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                    ConstOrV_Float64_f64::new_Float64(value_f64),
                );
                return AssemblerOpInterface_4a7d::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(diff),
                    ConstOrV_Word32_u32::new(0),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ReduceConvertUntaggedToJSPrimitive(
        this: *mut Self,
        input: V_Untagged,
        kind: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V_JSPrimitive {
        match kind {
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt => {
                let input_w64 = V_Word64::Cast_Untagged(input);
                rt::large!(done, Label_BigInt);
                Label_BigInt::ctor_84a4(done, this, LabelBase_0_BigInt::kUnknown, SourceLocation::CurrentIfDebug());
                let _done = rt::guard(done);
                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_BigInt(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_4a7d::Word64Equal(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(input_w64),
                            ConstOrV_Word64_usize::new(0),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_V_BigInt::new_V_BigInt_0(Self::AllocateBigInt(
                        this,
                        V_Word32::Invalid(),
                        V_Word64::Invalid(),
                    )),
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterface_4a7d::Word32BitwiseOr(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new(BitField_u32_8_24::encode(1)),
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::TruncateWord64ToWord32(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::Word64ShiftRightLogical(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word64_usize::new_Word64(input_w64),
                                ConstOrV_Word32_u32::new((63 - BitField_bool_0_1::kShift) as u32),
                            )),
                        )),
                    );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterface_4a7d::Word64ShiftRightArithmetic(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_Word64(input_w64),
                        ConstOrV_Word32_u32::new(63),
                    );
                    let absolute_value = AssemblerOpInterface_4a7d::Word64Sub(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::Word64BitwiseXor(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(input_w64),
                            ConstOrV_Word64_usize::new_Word64(sign_mask),
                        )),
                        ConstOrV_Word64_usize::new_Word64(sign_mask),
                    );
                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_BigInt(
                        &raw mut (*Self::Asm(this))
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
                        &tuple_V_BigInt::new_V_BigInt_0(Self::AllocateBigInt(this, bitfield, absolute_value)),
                    );
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_BigInt(
                        &raw mut (*Self::Asm(this))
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
                        &tuple_V_BigInt::new_V_BigInt_0(Self::AllocateBigInt(
                            this,
                            AssemblerOpInterface_4a7d::Word32Constant_u32(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                bitfield,
                            ),
                            input_w64,
                        )),
                    );
                }
                let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_BigInt(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_961: *mut bool = get_0_bool_V_BigInt(&raw mut parts);
                let result: *mut V_BigInt = get_1_bool_V_BigInt(&raw mut parts);
                return V_JSPrimitive::new_BigInt(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word32().base) {
                    let input_w32 = V_Word32::Cast_Untagged(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        if SmiValuesAre32Bits() {
                            return V_JSPrimitive::new_Smi(AssemblerOpInterface_4a7d::TagSmi(
                                &raw mut (*Self::Asm(this))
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
                        rt::large!(done, Label_Number);
                        Label_Number::ctor_3b26(
                            done,
                            this,
                            LabelBase_0_Number::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        rt::large!(overflow, Label);
                        Label::ctor_af04(overflow, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                        let _overflow = rt::guard(overflow);
                        Self::TagSmiOrOverflow(this, input_w32, overflow, done);
                        let mut parts_2 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            overflow,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_979: *mut bool = get_0_bool_1102(&raw mut parts_2);
                        if SuppressUnusedWarning(*is_bound_979) {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
                                &raw mut (*Self::Asm(this))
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
                                &tuple_V_Number::new_V_HeapNumber_0(Self::AllocateHeapNumber(
                                    this,
                                    AssemblerOpInterface_4a7d::ChangeInt32ToFloat64(
                                        &raw mut (*Self::Asm(this))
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
                                    ),
                                )),
                            );
                        }
                        let mut parts_3 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_984: *mut bool = get_0_bool_V_Number(&raw mut parts_3);
                        let result: *mut V_Number = get_1_bool_V_Number(&raw mut parts_3);
                        return V_JSPrimitive::new_Number(*result);
                    } else {
                        let _cmp = CmpEQImpl_a0ad(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::large!(done, Label_Number);
                        Label_Number::ctor_3b26(
                            done,
                            this,
                            LabelBase_0_Number::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Number(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Uint32LessThanOrEqual(
                                    &raw mut (*Self::Asm(this))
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
                                    ConstOrV_Word32_u32::new(Smi::kMaxValue as u32),
                                ),
                                branch_hint::kNone,
                            ),
                            done,
                            &tuple_V_Number::new_V_Smi_0(AssemblerOpInterface_4a7d::TagSmi(
                                &raw mut (*Self::Asm(this))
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
                            )),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            &tuple_V_Number::new_V_HeapNumber_0(Self::AllocateHeapNumber(
                                this,
                                AssemblerOpInterface_4a7d::ChangeUint32ToFloat64(
                                    &raw mut (*Self::Asm(this))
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
                                ),
                            )),
                        );
                        let mut parts_4 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_996: *mut bool = get_0_bool_V_Number(&raw mut parts_4);
                        let result: *mut V_Number = get_1_bool_V_Number(&raw mut parts_4);
                        return V_JSPrimitive::new_Number(*result);
                    }
                } else if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word64().base) {
                    let input_w64 = V_Word64::Cast_Untagged(input);
                    if input_interpretation == convert_untagged_to_js_primitive_op_input_interpretation::kSigned {
                        rt::large!(done, Label_Number);
                        Label_Number::ctor_3b26(
                            done,
                            this,
                            LabelBase_0_Number::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        rt::large!(outside_smi_range, Label);
                        Label::ctor_af04(
                            outside_smi_range,
                            this,
                            LabelBase_0::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _outside_smi_range = rt::guard(outside_smi_range);
                        let v32 = AssemblerOpInterface_4a7d::TruncateWord64ToWord32(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(input_w64),
                        );
                        let v64 = AssemblerOpInterface_4a7d::ChangeInt32ToInt64(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(v32),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Word64Equal(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word64_usize::new_Word64(v64),
                                    ConstOrV_Word64_usize::new_Word64(input_w64),
                                ),
                                branch_hint::kNone,
                            ),
                            outside_smi_range,
                            rt::zeroed!(tuple),
                        );
                        Self::TagSmiOrOverflow(this, v32, outside_smi_range, done);
                        let mut parts_5 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            outside_smi_range,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_1016: *mut bool = get_0_bool_1102(&raw mut parts_5);
                        if SuppressUnusedWarning(*is_bound_1016) {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
                                &raw mut (*Self::Asm(this))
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
                                &tuple_V_Number::new_V_HeapNumber_0(Self::AllocateHeapNumber(
                                    this,
                                    AssemblerOpInterface_4a7d::ChangeInt64ToFloat64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word64_usize::new_Word64(input_w64),
                                    ),
                                )),
                            );
                        }
                        let mut parts_6 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_1021: *mut bool = get_0_bool_V_Number(&raw mut parts_6);
                        let result: *mut V_Number = get_1_bool_V_Number(&raw mut parts_6);
                        return V_JSPrimitive::new_Number(*result);
                    } else {
                        let _cmp = CmpEQImpl_a0ad(
                            input_interpretation,
                            convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::large!(done, Label_Number);
                        Label_Number::ctor_3b26(
                            done,
                            this,
                            LabelBase_0_Number::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_5 = rt::guard(done);
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Number(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Uint64LessThanOrEqual(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word64_usize::new_Word64(input_w64),
                                    ConstOrV_Word64_usize::new(Smi::kMaxValue as usize),
                                ),
                                branch_hint::kNone,
                            ),
                            done,
                            &tuple_V_Number::new_V_Smi_0(AssemblerOpInterface_4a7d::TagSmi(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::TruncateWord64ToWord32(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word64_usize::new_Word64(input_w64),
                                )),
                            )),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            &tuple_V_Number::new_V_HeapNumber_0(Self::AllocateHeapNumber(
                                this,
                                AssemblerOpInterface_4a7d::ChangeInt64ToFloat64(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word64_usize::new_Word64(input_w64),
                                ),
                            )),
                        );
                        let mut parts_7 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_1033: *mut bool = get_0_bool_V_Number(&raw mut parts_7);
                        let result: *mut V_Number = get_1_bool_V_Number(&raw mut parts_7);
                        return V_JSPrimitive::new_Number(*result);
                    }
                } else {
                    let input_f64 = V_Float64::Cast_Untagged(input);
                    rt::large!(done, Label_Number);
                    Label_Number::ctor_3b26(done, this, LabelBase_0_Number::kUnknown, SourceLocation::CurrentIfDebug());
                    let _done_6 = rt::guard(done);
                    rt::large!(outside_smi_range, Label);
                    Label::ctor_af04(outside_smi_range, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                    let _outside_smi_range_2 = rt::guard(outside_smi_range);
                    let v32 = AssemblerOpInterface_4a7d::TruncateFloat64ToInt32OverflowUndefined(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Float64_f64::new_Float64(input_f64),
                    );
                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_4a7d::Float64Equal(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::ChangeInt32ToFloat64(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word32_u32::new_Word32(v32),
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        outside_smi_range,
                        rt::zeroed!(tuple),
                    );
                    if minus_zero_mode == check_for_minus_zero_mode::kCheckForMinusZero {
                        {
                            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Word32Equal(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Word32_u32::new_Word32(v32),
                                                ConstOrV_Word32_u32::new(0),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Int32LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Word32_u32::new_Word32(
                                                    AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                                                        &raw mut (*Self::Asm(this))
                                                            .base_NumberBuiltinsReducer_5626
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base,
                                                        ConstOrV_Float64_f64::new_Float64(input_f64),
                                                    ),
                                                ),
                                                ConstOrV_Word32_u32::new(0),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        outside_smi_range,
                                        rt::zeroed!(tuple),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                    }
                    Self::TagSmiOrOverflow(this, v32, outside_smi_range, done);
                    let mut parts_8 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        outside_smi_range,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let is_bound_1062: *mut bool = get_0_bool_1102(&raw mut parts_8);
                    if SuppressUnusedWarning(*is_bound_1062) {
                        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
                            &raw mut (*Self::Asm(this))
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
                            &tuple_V_Number::new_V_HeapNumber_0(Self::AllocateHeapNumber(this, input_f64)),
                        );
                    }
                    let mut parts_9 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Number(
                        &raw mut (*Self::Asm(this))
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
                        SourceLocation::CurrentIfDebug(),
                    );
                    let is_bound_1066: *mut bool = get_0_bool_V_Number(&raw mut parts_9);
                    let result: *mut V_Number = get_1_bool_V_Number(&raw mut parts_9);
                    return V_JSPrimitive::new_Number(*result);
                }
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber => {
                let mut f64_input = V_Float64::new();
                if op_eq_MaybeRegisterRepresentation(input_rep.base, RegisterRepresentation::Word32().base) {
                    f64_input = AssemblerOpInterface_4a7d::ChangeInt32ToFloat64(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Untagged(input)),
                    );
                } else {
                    f64_input = V_Float64::Cast_Untagged(input);
                }
                return V_JSPrimitive::new_HeapNumber(Self::AllocateHeapNumber(this, f64_input));
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined => {
                let input_f64 = V_Float64::Cast_Untagged(input);
                rt::large!(done, Label_Union_HeapNumber_Undefined);
                Label_Union_HeapNumber_Undefined::ctor_919b(
                    done,
                    this,
                    LabelBase_0_Union_HeapNumber_Undefined::kUnknown,
                    SourceLocation::CurrentIfDebug(),
                );
                let _done_7 = rt::guard(done);
                rt::large!(allocate_heap_number, Label);
                Label::ctor_af04(allocate_heap_number, this, LabelBase_0::kUnknown, SourceLocation::CurrentIfDebug());
                let _allocate_heap_number = rt::guard(allocate_heap_number);
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_4a7d::Float64IsNaN(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        input_f64,
                                    ),
                                    branch_hint::kFalse,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // ...and only if {input} is a NaN, perform the expensive signaling
                            // NaN bit check. See http://crbug.com/v8/8264 for details.
                            let mut need_hole_check: bool = false;
                            let mut need_undefined_check: bool = false;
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
                            let mut high_word = OptionalV_Word32::new();
                            if need_hole_check {
                                high_word =
                                    OptionalV_Word32::new_Word32(AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(input_f64),
                                    ));
                                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Union_HeapNumber_Undefined(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_4a7d::Word32Equal(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Word32_u32::new_Word32(high_word.value()),
                                            ConstOrV_Word32_u32::new(kHoleNanUpper32),
                                        ),
                                        branch_hint::kNone,
                                    ),
                                    done,
                                    &tuple_V_Union_HeapNumber_Undefined::new_V_Undefined_0(
                                        AssemblerOpInterface_4a7d::HeapConstant_Undefined(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            FactoryBase_Factory::undefined_value(
                                                (*this).factory_ as *mut FactoryBase_Factory,
                                            ),
                                        ),
                                    ),
                                );
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV_Word32::new_Word32(
                                        AssemblerOpInterface_4a7d::Float64ExtractHighWord32(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                        ),
                                    );
                                }
                                AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Union_HeapNumber_Undefined(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_4a7d::Word32Equal(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Word32_u32::new_Word32(high_word.value()),
                                            ConstOrV_Word32_u32::new(kUndefinedNanUpper32),
                                        ),
                                        branch_hint::kNone,
                                    ),
                                    done,
                                    &tuple_V_Union_HeapNumber_Undefined::new_V_Undefined_0(
                                        AssemblerOpInterface_4a7d::HeapConstant_Undefined(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            FactoryBase_Factory::undefined_value(
                                                (*this).factory_ as *mut FactoryBase_Factory,
                                            ),
                                        ),
                                    ),
                                );
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Union_HeapNumber_Undefined(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    &tuple_V_Union_HeapNumber_Undefined::new_V_HeapNumber_0(Self::AllocateHeapNumber(this, input_f64)),
                );
                let mut parts_10 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Union_HeapNumber_Undefined(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_1144: *mut bool = get_0_bool_62c0(&raw mut parts_10);
                let result: *mut V_Union_HeapNumber_Undefined = get_1_bool_821b(&raw mut parts_10);
                return V_JSPrimitive::new_Union_HeapNumber_Undefined(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                return V_JSPrimitive::new_Smi(AssemblerOpInterface_4a7d::TagSmi(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(V_Word32::Cast_Untagged(input)),
                ));
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean => {
                rt::large!(done, Label_Boolean);
                Label_Boolean::ctor_80e0(done, this, LabelBase_0_Boolean::kUnknown, SourceLocation::CurrentIfDebug());
                let _done_8 = rt::guard(done);
                {
                    let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(V_Word32::Cast_Untagged(input), branch_hint::kNone),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Boolean(
                                &raw mut (*Self::Asm(this))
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
                                &tuple_V_Boolean::new_V_True_0(AssemblerOpInterface_4a7d::HeapConstant_True(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    FactoryBase_Factory::true_value((*this).factory_ as *mut FactoryBase_Factory),
                                )),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Boolean(
                                &raw mut (*Self::Asm(this))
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
                                &tuple_V_Boolean::new_V_False_0(AssemblerOpInterface_4a7d::HeapConstant_False(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    FactoryBase_Factory::false_value((*this).factory_ as *mut FactoryBase_Factory),
                                )),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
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
                let mut parts_11 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Boolean(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    done,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_bound_1165: *mut bool = get_0_bool_V_Boolean(&raw mut parts_11);
                let result: *mut V_Boolean = get_1_bool_V_Boolean(&raw mut parts_11);
                return V_JSPrimitive::new_Boolean(*result);
            }
            convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {
                let input_w32 = V_Word32::Cast_Untagged(input);
                match input_interpretation {
                    convert_untagged_to_js_primitive_op_input_interpretation::kCharCode => {
                        return V_JSPrimitive::new_String_(Self::StringFromSingleCharCode(
                            this,
                            AssemblerOpInterface_4a7d::Word32BitwiseAnd(
                                &raw mut (*Self::Asm(this))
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
                                ConstOrV_Word32_u32::new(0xFFFF),
                            ),
                        ));
                    }
                    convert_untagged_to_js_primitive_op_input_interpretation::kCodePoint => {
                        return V_JSPrimitive::new_String_(Self::StringFromSingleCodePoint(
                            this,
                            input_w32,
                            unicode_encoding::UTF32,
                        ));
                    }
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
    pub unsafe fn ReduceFloatUnary(
        this: *mut Self,
        input: V_Float,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> V_Float {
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
                    let input_f64 = V_Float64::Cast_Float(input);
                    if FloatUnaryOp::IsSupported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 = AssemblerOpInterface_4a7d::Float64Constant(
                        &raw mut (*Self::Asm(this))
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
                    let minus_two_52 = AssemblerOpInterface_4a7d::Float64Constant(
                        &raw mut (*Self::Asm(this))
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
                        rt::large!(done, Label_Float64);
                        Label_Float64::ctor_12f1(
                            done,
                            this,
                            LabelBase_0_Float64::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done = rt::guard(done);
                        {
                            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new(0.0),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kTrue,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(two_52),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kFalse,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Add(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(two_52),
                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                        )),
                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(temp1),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                        &raw mut (*Self::Asm(this))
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
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_0(
                                            AssemblerOpInterface_4a7d::Float64Add(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                                ConstOrV_Float64_f64::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    {
                                        let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface_4a7d::Float64Equal(
                                                            &raw mut (*Self::Asm(this))
                                                                .base_NumberBuiltinsReducer_5626
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                                            ConstOrV_Float64_f64::new(0.0),
                                                        ),
                                                        branch_hint::kFalse,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                                    &raw mut (*Self::Asm(this))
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
                                                    &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                                );
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                {
                                                    let mut state =
                                                        rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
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
                                                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                                        &raw mut (*Self::Asm(this))
                                                                            .base_NumberBuiltinsReducer_5626
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base,
                                                                        ConstOrV_Float64_f64::new_Float64(input_f64),
                                                                        ConstOrV_Float64_f64::new_Float64(minus_two_52),
                                                                    ),
                                                                    branch_hint::kFalse,
                                                                ),
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64));
                                                        } else if iteration == 1 && {
                                                            bound =
                                                                AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                                                    &raw mut (*Self::Asm(this))
                                                                        .base_NumberBuiltinsReducer_5626
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base,
                                                                    &raw mut state,
                                                                )
                                                                    as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConstOrV_Float64_f64::new(-0.0),
                                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                            );
                                                            let temp2 = AssemblerOpInterface_4a7d::Float64Sub(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConstOrV_Float64_f64::new_Float64(
                                                                    AssemblerOpInterface_4a7d::Float64Add(
                                                                        &raw mut (*Self::Asm(this))
                                                                            .base_NumberBuiltinsReducer_5626
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base,
                                                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                                                        ConstOrV_Float64_f64::new_Float64(temp1),
                                                                    ),
                                                                ),
                                                                ConstOrV_Float64_f64::new_Float64(two_52),
                                                            );
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface_4a7d::Float64LessThan(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp1), ConstOrV_Float64_f64::new_Float64(temp2)), branch_hint::kNone), done, &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Sub(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Sub(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Sub(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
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
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Float64(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_3895: *mut bool = get_0_bool_V_Float64(&raw mut parts);
                        let result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts);
                        return V_Float::new_Float64(*result);
                    } else if kind == float_unary_op_kind::kRoundDown {
                        rt::large!(done, Label_Float64);
                        Label_Float64::ctor_12f1(
                            done,
                            this,
                            LabelBase_0_Float64::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_2 = rt::guard(done);
                        {
                            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new(0.0),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kTrue,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(two_52),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kFalse,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Add(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(two_52),
                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                        )),
                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(temp1),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                        &raw mut (*Self::Asm(this))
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
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_0(
                                            AssemblerOpInterface_4a7d::Float64Sub(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                                ConstOrV_Float64_f64::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    {
                                        let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface_4a7d::Float64Equal(
                                                            &raw mut (*Self::Asm(this))
                                                                .base_NumberBuiltinsReducer_5626
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                                            ConstOrV_Float64_f64::new(0.0),
                                                        ),
                                                        branch_hint::kFalse,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                                    &raw mut (*Self::Asm(this))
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
                                                    &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                                );
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                {
                                                    let mut state =
                                                        rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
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
                                                            bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                                        &raw mut (*Self::Asm(this))
                                                                            .base_NumberBuiltinsReducer_5626
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base,
                                                                        ConstOrV_Float64_f64::new_Float64(input_f64),
                                                                        ConstOrV_Float64_f64::new_Float64(minus_two_52),
                                                                    ),
                                                                    branch_hint::kFalse,
                                                                ),
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64));
                                                        } else if iteration == 1 && {
                                                            bound =
                                                                AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                                                    &raw mut (*Self::Asm(this))
                                                                        .base_NumberBuiltinsReducer_5626
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base,
                                                                    &raw mut state,
                                                                )
                                                                    as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConstOrV_Float64_f64::new(-0.0),
                                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                            );
                                                            let temp2 = AssemblerOpInterface_4a7d::Float64Sub(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                ConstOrV_Float64_f64::new_Float64(
                                                                    AssemblerOpInterface_4a7d::Float64Add(
                                                                        &raw mut (*Self::Asm(this))
                                                                            .base_NumberBuiltinsReducer_5626
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base
                                                                            .base,
                                                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                                                        ConstOrV_Float64_f64::new_Float64(temp1),
                                                                    ),
                                                                ),
                                                                ConstOrV_Float64_f64::new_Float64(two_52),
                                                            );
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIfNot_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface_4a7d::Float64LessThan(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(temp2), ConstOrV_Float64_f64::new_Float64(temp1)), branch_hint::kNone), done, &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Sub(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-0.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, done, &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Sub(&raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(-1.0), ConstOrV_Float64_f64::new_Float64(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                                &raw mut (*Self::Asm(this))
                                                                    .base_NumberBuiltinsReducer_5626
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
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                        let mut parts_2 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Float64(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_3946: *mut bool = get_0_bool_V_Float64(&raw mut parts_2);
                        let result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts_2);
                        return V_Float::new_Float64(*result);
                    } else if kind == float_unary_op_kind::kRoundTiesEven {
                        rt::large!(done, Label_Float64);
                        Label_Float64::ctor_12f1(
                            done,
                            this,
                            LabelBase_0_Float64::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_3 = rt::guard(done);
                        let value = AssemblerOpInterface_4a7d::Float64RoundDown(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(input_f64),
                        );
                        let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(input_f64),
                            ConstOrV_Float64_f64::new_Float64(value),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Float64LessThan(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Float64_f64::new_Float64(temp1),
                                    ConstOrV_Float64_f64::new(0.5),
                                ),
                                branch_hint::kNone,
                            ),
                            done,
                            &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(value),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Float64LessThan(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Float64_f64::new(0.5),
                                    ConstOrV_Float64_f64::new_Float64(temp1),
                                ),
                                branch_hint::kNone,
                            ),
                            done,
                            &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Add(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Float64_f64::new_Float64(value),
                                ConstOrV_Float64_f64::new(1.0),
                            )),
                        );
                        let temp2 = AssemblerOpInterface_4a7d::Float64Mod(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(value),
                            ConstOrV_Float64_f64::new(2.0),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                            &raw mut (*Self::Asm(this))
                                .base_NumberBuiltinsReducer_5626
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_4a7d::Float64Equal(
                                    &raw mut (*Self::Asm(this))
                                        .base_NumberBuiltinsReducer_5626
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Float64_f64::new_Float64(temp2),
                                    ConstOrV_Float64_f64::new(0.0),
                                ),
                                branch_hint::kNone,
                            ),
                            done,
                            &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(value),
                        );
                        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                            &raw mut (*Self::Asm(this))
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
                            &tuple_ConstOrV_Float64_f64::new_V_Float64_0(AssemblerOpInterface_4a7d::Float64Add(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Float64_f64::new_Float64(value),
                                ConstOrV_Float64_f64::new(1.0),
                            )),
                        );
                        let mut parts_3 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Float64(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_3976: *mut bool = get_0_bool_V_Float64(&raw mut parts_3);
                        let result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts_3);
                        return V_Float::new_Float64(*result);
                    } else if kind == float_unary_op_kind::kRoundToZero {
                        rt::large!(done, Label_Float64);
                        Label_Float64::ctor_12f1(
                            done,
                            this,
                            LabelBase_0_Float64::kUnknown,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let _done_4 = rt::guard(done);
                        {
                            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new(0.0),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(two_52),
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                            ),
                                            branch_hint::kFalse,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Add(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(two_52),
                                            ConstOrV_Float64_f64::new_Float64(input_f64),
                                        )),
                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThan(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                            ),
                                            branch_hint::kNone,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_0(
                                            AssemblerOpInterface_4a7d::Float64Sub(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(temp1),
                                                ConstOrV_Float64_f64::new(1.0),
                                            ),
                                        ),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                        &raw mut (*Self::Asm(this))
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
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(temp1),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64Equal(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                ConstOrV_Float64_f64::new(0.0),
                                            ),
                                            branch_hint::kFalse,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                    );
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_Float64(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConditionWithHint::new(
                                            AssemblerOpInterface_4a7d::Float64LessThanOrEqual(
                                                &raw mut (*Self::Asm(this))
                                                    .base_NumberBuiltinsReducer_5626
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConstOrV_Float64_f64::new_Float64(input_f64),
                                                ConstOrV_Float64_f64::new_Float64(minus_two_52),
                                            ),
                                            branch_hint::kFalse,
                                        ),
                                        done,
                                        &tuple_ConstOrV_Float64_f64::new_V_Float64_ref_0(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterface_4a7d::Float64Sub(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new(-0.0),
                                        ConstOrV_Float64_f64::new_Float64(input_f64),
                                    );
                                    let temp2 = AssemblerOpInterface_4a7d::Float64Sub(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_4a7d::Float64Add(
                                            &raw mut (*Self::Asm(this))
                                                .base_NumberBuiltinsReducer_5626
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            ConstOrV_Float64_f64::new_Float64(two_52),
                                            ConstOrV_Float64_f64::new_Float64(temp1),
                                        )),
                                        ConstOrV_Float64_f64::new_Float64(two_52),
                                    );
                                    {
                                        let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface_4a7d::Float64LessThan(
                                                            &raw mut (*Self::Asm(this))
                                                                .base_NumberBuiltinsReducer_5626
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConstOrV_Float64_f64::new_Float64(temp1),
                                                            ConstOrV_Float64_f64::new_Float64(temp2),
                                                        ),
                                                        branch_hint::kNone,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                                    &raw mut (*Self::Asm(this))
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
                                                    &tuple_ConstOrV_Float64_f64::new_V_Float64_0(
                                                        AssemblerOpInterface_4a7d::Float64Sub(
                                                            &raw mut (*Self::Asm(this))
                                                                .base_NumberBuiltinsReducer_5626
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConstOrV_Float64_f64::new(-0.0),
                                                            ConstOrV_Float64_f64::new_Float64(
                                                                AssemblerOpInterface_4a7d::Float64Sub(
                                                                    &raw mut (*Self::Asm(this))
                                                                        .base_NumberBuiltinsReducer_5626
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base
                                                                        .base,
                                                                    ConstOrV_Float64_f64::new_Float64(temp2),
                                                                    ConstOrV_Float64_f64::new(1.0),
                                                                ),
                                                            ),
                                                        ),
                                                    ),
                                                );
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Float64(
                                                    &raw mut (*Self::Asm(this))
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
                                                    &tuple_ConstOrV_Float64_f64::new_V_Float64_0(
                                                        AssemblerOpInterface_4a7d::Float64Sub(
                                                            &raw mut (*Self::Asm(this))
                                                                .base_NumberBuiltinsReducer_5626
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            ConstOrV_Float64_f64::new(-0.0),
                                                            ConstOrV_Float64_f64::new_Float64(temp2),
                                                        ),
                                                    ),
                                                );
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                                    &raw mut (*Self::Asm(this))
                                                        .base_NumberBuiltinsReducer_5626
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
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*Self::Asm(this))
                                            .base_NumberBuiltinsReducer_5626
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
                        let mut parts_4 = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_Float64(
                            &raw mut (*Self::Asm(this))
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
                            SourceLocation::CurrentIfDebug(),
                        );
                        let is_bound_4031: *mut bool = get_0_bool_V_Float64(&raw mut parts_4);
                        let result: *mut V_Float64 = get_1_bool_V_Float64(&raw mut parts_4);
                        return V_Float::new_Float64(*result);
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        V_Float::new_OpIndex(UniformReducerAdapter_7556::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
            this as *mut UniformReducerAdapter_7556,
            input,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn StringFromSingleCharCode(this: *mut Self, code: V_Word32) -> V_String_ {
        rt::large!(done, Label_String_);
        Label_String_::ctor_f7e2(done, this, LabelBase_0_String_::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        {
            let mut state = rt::room!(AssemblerOpInterface_4a7d_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_EndIf(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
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
                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindIf(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_4a7d::Uint32LessThanOrEqual(
                                &raw mut (*Self::Asm(this))
                                    .base_NumberBuiltinsReducer_5626
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(code),
                                ConstOrV_Word32_u32::new(String_::kMaxOneByteCharCode as u32),
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Load the string for the {code} directly from the roots table.
                    let index = AssemblerOpInterface_4a7d::ChangeUint32ToUintPtr(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        code,
                    );
                    let entry = V_String_::new_OpIndex(AssemblerOpInterface_4a7d::LoadOffHeap_OptionalOpIndex(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        AssemblerOpInterface_4a7d::LoadRootRegister(
                            &raw mut (*Self::Asm(this))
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
                        OptionalOpIndex::new_OpIndex(index.base),
                        IsolateData::root_slot_offset(root_index::kFirstSingleCharacterString),
                        MemoryRepresentation::UncompressedTaggedPointer(),
                    ));
                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_String_(
                        &raw mut (*Self::Asm(this))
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
                        &tuple_V_String_::new_V_String__ref_0(entry),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_4a7d::ControlFlowHelper_BindElse(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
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
                    let mut string = Self::AllocateSeqTwoByteString(this, 1, allocation_type::kYoung);
                    AssemblerOpInterface_4a7d::InitializeElement_SeqTwoByteString_Word32(
                        &raw mut (*Self::Asm(this))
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
                    AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_String_(
                        &raw mut (*Self::Asm(this))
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
                        &tuple_V_String_::new_V_SeqTwoByteString_0(
                            AssemblerOpInterface_4a7d::FinishInitialization_SeqTwoByteString(
                                &raw mut (*Self::Asm(this))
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
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_4a7d::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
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
        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_String_(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_4470: *mut bool = get_0_bool_V_String_(&raw mut parts);
        let result: *mut V_String_ = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn StringFromSingleCodePoint(
        this: *mut Self,
        codepoint: V_Word32,
        encoding: UnicodeEncoding,
    ) -> V_String_ {
        rt::large!(done, Label_String_);
        Label_String_::ctor_f7e2(done, this, LabelBase_0_String_::kUnknown, SourceLocation::CurrentIfDebug());
        let _done = rt::guard(done);
        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label_String_(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(
                AssemblerOpInterface_4a7d::Uint32LessThan(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(codepoint),
                    ConstOrV_Word32_u32::new(0x10000),
                ),
                branch_hint::kTrue,
            ),
            done,
            &tuple_V_String_::new_V_String__0(Self::StringFromSingleCharCode(this, codepoint)),
        );
        let mut code = V_Word32::new();
        match encoding {
            unicode_encoding::UTF16 => {
                code = codepoint;
            }
            unicode_encoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset = AssemblerOpInterface_4a7d::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    0xD800 - (0x10000 >> 10),
                );
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead = AssemblerOpInterface_4a7d::Word32Add(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Word32ShiftRightLogical(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(codepoint),
                        ConstOrV_Word32_u32::new(10),
                    )),
                    ConstOrV_Word32_u32::new_Word32(lead_offset),
                );
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterface_4a7d::Word32Add(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Word32BitwiseAnd(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(codepoint),
                        ConstOrV_Word32_u32::new(0x3FF),
                    )),
                    ConstOrV_Word32_u32::new(0xDC00),
                );
                code = AssemblerOpInterface_4a7d::Word32BitwiseOr(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_4a7d::Word32ShiftLeft(
                        &raw mut (*Self::Asm(this))
                            .base_NumberBuiltinsReducer_5626
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(trail),
                        ConstOrV_Word32_u32::new(16),
                    )),
                    ConstOrV_Word32_u32::new_Word32(lead),
                );
            }
            _ => {}
        }
        let mut string = Self::AllocateSeqTwoByteString(this, 2, allocation_type::kYoung);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::ForSeqTwoByteStringCharacter();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterface_4a7d::InitializeElement_SeqTwoByteString_Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut string,
            &raw const access,
            ConstOrV_Word64_usize::new(0),
            code,
        );
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_String_(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            &tuple_V_String_::new_V_SeqTwoByteString_0(
                AssemblerOpInterface_4a7d::FinishInitialization_SeqTwoByteString(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    &raw mut string,
                ),
            ),
        );
        let mut parts = AssemblerOpInterface_4a7d::ControlFlowHelper_Bind_Label_String_(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_4517: *mut bool = get_0_bool_V_String_(&raw mut parts);
        let result: *mut V_String_ = get_1_bool_V_String_(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn AllocateSeqTwoByteString(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized_SeqTwoByteString {
        AssemblerOpInterface_4a7d::CodeComment(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            CodeAssembler_MessageWithSourceLocation::new(
                c"AllocateSeqTwoByteString".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_818f6.p() }),
            ),
        );
        // Allocate a new string object.
        let mut string = AssemblerOpInterface_4a7d::Allocate_SeqTwoByteString(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new(SeqTwoByteString::SizeFor(length as i32) as usize),
            type_,
            kTaggedAligned,
        );
        AssemblerOpInterface_4a7d::Initialize_SeqTwoByteString(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut string,
            AssemblerOpInterface_4a7d::Word32Constant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                0,
            )
            .base,
            MemoryRepresentation::Uint32(),
            kNoWriteBarrier,
            SeqTwoByteString::SizeFor(length as i32).wrapping_sub(kObjectAlignment as i32),
        );
        AssemblerOpInterface_4a7d::InitializeField_SeqTwoByteString_Object_Map(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut string,
            &AccessBuilderTS::ForMap(kMapWriteBarrier),
            AssemblerOpInterface_4a7d::SeqTwoByteStringMapConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ),
        );
        AssemblerOpInterface_4a7d::InitializeField_SeqTwoByteString_String__Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut string,
            &AccessBuilderTS::ForStringLength(),
            ConstOrV_Word32_u32::new(length),
        );
        AssemblerOpInterface_4a7d::InitializeField_SeqTwoByteString_Name_Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut string,
            &AccessBuilderTS::ForNameRawHashField(),
            ConstOrV_Word32_u32::new(Name::kEmptyHashField as u32),
        );
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    // Pass {bitfield} = {digit} = OpIndex::Invalid() to construct the canonical
    // 0n BigInt.
    #[inline]
    pub unsafe fn AllocateBigInt(this: *mut Self, bitfield: V_Word32, digit: V_Word64) -> V_BigInt {
        if Assembler_e670::generating_unreachable_operations(Self::Asm(this)) {
            return V_BigInt::Invalid();
        }
        let map = AssemblerOpInterface_4a7d::HeapConstant_Map(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            FactoryBase_Factory::bigint_map((*this).factory_ as *mut FactoryBase_Factory),
        );
        let mut bigint = AssemblerOpInterface_4a7d::Allocate_FreshlyAllocatedBigInt(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_4a7d::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                BigInt::SizeFor(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize,
            )),
            allocation_type::kYoung,
            kTaggedAligned,
        );
        AssemblerOpInterface_4a7d::InitializeField_FreshlyAllocatedBigInt(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut bigint,
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            V_Any::new_Map(map),
        );
        AssemblerOpInterface_4a7d::InitializeField_FreshlyAllocatedBigInt(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut bigint,
            &AccessBuilder::ForBigIntBitfield(),
            V_Any::new_Word32(if bitfield.base.valid() {
                bitfield
            } else {
                AssemblerOpInterface_4a7d::Word32Constant_u32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    MachineLoweringReducer_43c5_AllocateBigInt_zero_bitfield,
                )
            }),
        );
        if digit.base.valid() {
            AssemblerOpInterface_4a7d::InitializeField_FreshlyAllocatedBigInt(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                &raw mut bigint,
                &AccessBuilder::ForBigIntLeastSignificantDigit64(),
                V_Any::new_Word64(digit),
            );
        }
        V_BigInt::Cast_FreshlyAllocatedBigInt(AssemblerOpInterface_4a7d::FinishInitialization_FreshlyAllocatedBigInt(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            &raw mut bigint,
        ))
    }
}

pub const MachineLoweringReducer_43c5_AllocateBigInt_zero_bitfield: u32 = 0;

impl MachineLoweringReducer_43c5 {
    #[inline]
    pub unsafe fn TagSmiOrOverflow(this: *mut Self, input: V_Word32, overflow: *mut Label, done: *mut Label_Number) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterface_4a7d::Int32AddCheckOverflow(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(input),
            ConstOrV_Word32_u32::new_Word32(input),
        );
        let check = AssemblerOpInterface_4a7d::Projection_1_Word32_Word32(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            add,
        );
        AssemblerOpInterface_4a7d::ControlFlowHelper_GotoIf_Label(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            ConditionWithHint::new(check, branch_hint::kFalse),
            overflow,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_4a7d::ControlFlowHelper_Goto_Label_Number(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            done,
            &tuple_V_Number::new_V_Smi_0(AssemblerOpInterface_4a7d::BitcastWord32ToSmi(
                &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_4a7d::Projection_0_Word32_Word32(
                    &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
                    add,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn AllocateHeapNumber(this: *mut Self, value: V_Float64) -> V_HeapNumber {
        AssemblerOpInterface_4a7d::AllocateHeapNumberWithValue(
            &raw mut (*Self::Asm(this)).base_NumberBuiltinsReducer_5626.base.base.base.base.base.base.base.base,
            value,
            (*this).factory_,
        )
    }
}
