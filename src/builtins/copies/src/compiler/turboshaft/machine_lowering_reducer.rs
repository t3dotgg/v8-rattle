// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::lib::tuple::{
    TupleBigIntV, TupleBooleanV, TupleFloat64, TupleFloat64V, TupleStringV, TupleWord32, TupleWord32VBool, tuple,
    tuple_2, tuple_5,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitFieldU32_8_24};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_810_VALUE;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, HOLE_NAN_UPPER32, MAX_SAFE_INTEGER, OBJECT_ALIGNMENT,
    UNDEFINED_NAN_UPPER32, UnicodeEncoding,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MINUS_ZERO_BITS, MINUS_ZERO_HI_BITS, MINUS_ZERO_LO_BITS};
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState,
    EmitProjectionReducerBytecodeHandlerReducer, GraphEmitterBytecodeHandlerReducer, Label, LabelBase,
    LabelBaseFloat64, LabelBaseHeapNumber, LabelBaseLikelyness, LabelBaseNumber, LabelBaseWord32NoLoop, LabelBase_2,
    LabelHeapNumber, LabelNumber, Label_2, ReducerBase, Uninitialized,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, FloatWithBits, OptionalOpIndex, OptionalV,
    UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, VHeapNumber, VNumber, VUntagged, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{MachineLoweringReducer, ZERO_BITFIELD};
use crate::src::compiler::turboshaft::operations::{
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, FloatUnaryOp,
    FloatUnaryOpKind, NumericKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, eq,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterBytecodeHandlerReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_eq_impl_input_interpretation;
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
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::union::UnionHeapNumberBigInt_2;
use crate::src::roots::roots::RootIndex;

impl MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn reduce_float_is(
        this: *mut Self,
        value: V<UntaggedUnionFloat32>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<WordWithBits<32>> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<FloatWithBits<32>>::cast::<UntaggedUnionFloat32>(value);
                    let diff = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float32_sub(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVFloat32::from_v(value_f32),
                        ConstOrVFloat32::from_v(value_f32),
                    );
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float32_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVFloat32::from_v(diff),
                        ConstOrVFloat32::from_v(diff),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        let value_f64 = V::<FloatWithBits<64>>::cast::<UntaggedUnionFloat32>(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVFloat64::from_v(value_f64),
                            ConstOrVFloat64::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                            >::float64_extract_high_word32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(value_f64),
                            )),
                            ConstOrVWord32::new(HOLE_NAN_UPPER32),
                        ),
                    ),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVFloat64::from_v(value_f64),
                            ConstOrVFloat64::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                            >::float64_extract_high_word32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(value_f64),
                            )),
                            ConstOrVWord32::new(UNDEFINED_NAN_UPPER32),
                        ),
                    ),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVFloat64::from_v(value_f64),
                            ConstOrVFloat64::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::from_v(hi),
                            ConstOrVWord32::new(UNDEFINED_NAN_UPPER32),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                    >::word32_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVWord32::from_v(hi),
                        ConstOrVWord32::new(HOLE_NAN_UPPER32),
                    )),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Finite => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(value_f64),
                    ConstOrVFloat64::from_v(value_f64),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(diff),
                    ConstOrVFloat64::from_v(diff),
                )
            }
            NumericKind::Integer => {
                let trunc =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_round_to_zero(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVFloat64::from_v(value_f64),
                    );
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(value_f64),
                    ConstOrVFloat64::from_v(trunc),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(diff),
                    ConstOrVFloat64::new(0.0),
                )
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let trunc =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_round_to_zero(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVFloat64::from_v(value_f64),
                    );
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(value_f64),
                    ConstOrVFloat64::from_v(trunc),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(diff), ConstOrVFloat64::new(0.0)), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                let in_range =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than_or_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVFloat64::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_abs(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(trunc),
                            ),
                        ),
                        ConstOrVFloat64::new(MAX_SAFE_INTEGER),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(in_range),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::truncate_float64_to_int32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32)))), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32), ConstOrVWord32::new(0)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64))), ConstOrVWord32::new(0)), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    Label<WordWithBits<32>>,
                    done = Label::<WordWithBits<32>>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::truncate_float64_to_int32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32)))), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32), ConstOrVWord32::new(0)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64))), ConstOrVWord32::new(0)), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let add =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int32_add_check_overflow(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVWord32::from_v(v32),
                        ConstOrVWord32::from_v(v32),
                    );
                let overflow =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::projection_word32_2::<1>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        add,
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(overflow, BranchHint::None),
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(0),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    Label<WordWithBits<32>>,
                    *const tuple<ConstOrVWord32>,
                    TupleWord32,
                    tuple<ConstOrVWord32>,
                    LabelBaseWord32NoLoop,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<ConstOrVWord32>::from_u_i32(1),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::bitcast_float64_to_word64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word64_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVWord64::from_v(value64),
                        ConstOrVWord64::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        Label<WordWithBits<32>>,
                        done = Label::<WordWithBits<32>>::construct::<
                            MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_low_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(value_lo), ConstOrVWord32::new(MINUS_ZERO_LO_BITS as u32)), BranchHint::None), done, &tuple::<ConstOrVWord32>::from_u_i32(0));
                    let value_hi = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                        Label<WordWithBits<32>>,
                        *const tuple<ConstOrVWord32>,
                        TupleWord32,
                        tuple<ConstOrVWord32>,
                        LabelBaseWord32NoLoop,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        done,
                        &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVWord32::from_v(value_hi),
                                ConstOrVWord32::new(MINUS_ZERO_HI_BITS as u32),
                            ),
                        ),
                    );
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVFloat64::from_v(value_f64),
                    ConstOrVFloat64::from_v(value_f64),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(diff),
                    ConstOrVWord32::new(0),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        input: VUntagged,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<UnionHeapNumberBigInt_2> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                let input_w64 =
                    V::<WordWithBits<64>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                rt::object!(
                    Label<BigInt>,
                    done = Label::<BigInt>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                    Label<BigInt>,
                    *const tuple<V<BigInt>>,
                    tuple<V<BigInt>>,
                    tuple<V<BigInt>>,
                    LabelBase<false, BigInt>,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word64_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord64::from_v(input_w64),
                            ConstOrVWord64::new(0),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &tuple::<V<BigInt>>::from_u_2(Self::allocate_bigint(
                        this,
                        V::<WordWithBits<32>>::invalid(),
                        V::<WordWithBits<64>>::invalid(),
                    )),
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_or(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::new(BitFieldU32_8_24::encode_u32::<
                                { BitFieldU32_8_24::MAX },
                                { BIT_FIELD_SHIFT_8 },
                            >(1)),
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                            >::truncate_word64_to_word32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVWord64::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                >::word64_shift_right_logical(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                    ConstOrVWord64::from_v(input_w64),
                                    ConstOrVWord32::new((63 - BIT_FIELD_SHIFT_0) as u32),
                                )),
                            )),
                        );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word64_shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64), ConstOrVWord32::new(63));
                    let absolute_value =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word64_sub(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord64::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                            >::word64_bitwise_xor(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVWord64::from_v(input_w64),
                                ConstOrVWord64::from_v(sign_mask),
                            )),
                            ConstOrVWord64::from_v(sign_mask),
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                        Label<BigInt>,
                        *const tuple<V<BigInt>>,
                        tuple<V<BigInt>>,
                        tuple<V<BigInt>>,
                        LabelBase<false, BigInt>,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        done,
                        &tuple::<V<BigInt>>::from_u_2(Self::allocate_bigint(this, bitfield, absolute_value)),
                    );
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                        Label<BigInt>,
                        *const tuple<V<BigInt>>,
                        tuple<V<BigInt>>,
                        tuple<V<BigInt>>,
                        LabelBase<false, BigInt>,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        done,
                        &tuple::<V<BigInt>>::from_u_2(Self::allocate_bigint(
                            this,
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                bitfield,
                            ),
                            input_w64,
                        )),
                    );
                }
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<BigInt>, TupleBigIntV, LabelBase<false, BigInt>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                V::<UnionHeapNumberBigInt_2>::from_v_bigint(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 =
                        V::<WordWithBits<32>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v_smi(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                            >::tag_smi_assembler(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVWord32::from_v(input_w32),
                            ));
                        }
                        rt::object!(
                            LabelNumber,
                            done = LabelNumber::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label_2,
                            overflow = Label_2::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        Self::tag_smi_or_overflow(this, input_w32, overflow, done);
                        let is_bound_979 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, overflow, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_979 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<VNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(this, AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(input_w32)))));
                        }
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelNumber, tuple_2<bool, VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        V::<UnionHeapNumberBigInt_2>::from_v_number(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            LabelNumber,
                            done = LabelNumber::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(input_w32), ConstOrVWord32::new(Smi::MAX_VALUE as u32)), BranchHint::None), done, &tuple::<VNumber>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::tag_smi_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(input_w32))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<VNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(this, AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_uint32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(input_w32)))));
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelNumber, tuple_2<bool, VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        V::<UnionHeapNumberBigInt_2>::from_v_number(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 =
                        V::<WordWithBits<64>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            LabelNumber,
                            done = LabelNumber::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label_2,
                            outside_smi_range = Label_2::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this,
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::truncate_word64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64));
                        let v64 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(v64), ConstOrVWord64::from_v(input_w64)), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_5));
                        Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                        let is_bound_1016 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, outside_smi_range, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_1016 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<VNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(this, AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64)))));
                        }
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelNumber, tuple_2<bool, VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        V::<UnionHeapNumberBigInt_2>::from_v_number(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            LabelNumber,
                            done = LabelNumber::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::uint64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64), ConstOrVWord64::new(Smi::MAX_VALUE as usize)), BranchHint::None), done, &tuple::<VNumber>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::tag_smi_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::truncate_word64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64))))));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<VNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(this, AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord64::from_v(input_w64)))));
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelNumber, tuple_2<bool, VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        V::<UnionHeapNumberBigInt_2>::from_v_number(result)
                    }
                } else {
                    let input_f64 =
                        V::<FloatWithBits<64>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                    rt::object!(
                        LabelNumber,
                        done = LabelNumber::construct::<
                            MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label_2,
                        outside_smi_range = Label_2::construct::<
                            MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::truncate_float64_to_int32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32)))), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_5));
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(v32), ConstOrVWord32::new(0)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64))), ConstOrVWord32::new(0)), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_5));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                    let is_bound_1062 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, outside_smi_range, SourceLocation::current_if_debug()).parts().0;
                    if is_bound_1062 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<LabelNumber, *const tuple<VNumber>, tuple<VNumber>, tuple<VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<VNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(this, input_f64)));
                    }
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelNumber, tuple_2<bool, VNumber>, LabelBaseNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                    V::<UnionHeapNumberBigInt_2>::from_v_number(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<FloatWithBits<64>> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_int32_to_float64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<
                            UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                        >(input)),
                    )
                } else {
                    V::<FloatWithBits<64>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input)
                };
                V::<UnionHeapNumberBigInt_2>::from_v_heap_number(Self::allocate_heap_number(this, f64_input))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                let input_f64 =
                    V::<FloatWithBits<64>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                rt::object!(
                    LabelHeapNumber,
                    done = LabelHeapNumber::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                rt::object!(
                    Label_2,
                    allocate_heap_number = Label_2::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_is_nan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, input_f64), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {input} is a NaN, perform the expensive signaling
                            // NaN bit check. See http://crbug.com/v8/8264 for details.
                            let mut need_hole_check = false;
                            let mut need_undefined_check = false;
                            match input_interpretation {
                                ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole => {
                                    need_hole_check = true;
                                }
                                ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                                | ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined => {
                                    if input_interpretation
                                        == ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                                    {
                                        need_hole_check = true;
                                    }
                                    need_undefined_check = true;
                                }
                                _ => {
                                    unreachable!();
                                }
                            }
                            let mut high_word = OptionalV::<WordWithBits<32>>::new();
                            if need_hole_check {
                                high_word = OptionalV::<WordWithBits<32>>::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                >::float64_extract_high_word32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                    ConstOrVFloat64::from_v(input_f64),
                                ));
                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<LabelHeapNumber, *const tuple<VHeapNumber>, tuple<VHeapNumber>, tuple<VHeapNumber>, LabelBaseHeapNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(high_word.value()), ConstOrVWord32::new(HOLE_NAN_UPPER32)), BranchHint::None), done, &tuple::<VHeapNumber>::from_u::<V<Undefined>, Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::heap_constant::<Undefined, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<WordWithBits<32>>::from_v(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                    >::float64_extract_high_word32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                            >,
                                        ConstOrVFloat64::from_v(input_f64),
                                    ));
                                }
                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<LabelHeapNumber, *const tuple<VHeapNumber>, tuple<VHeapNumber>, tuple<VHeapNumber>, LabelBaseHeapNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(high_word.value()), ConstOrVWord32::new(UNDEFINED_NAN_UPPER32)), BranchHint::None), done, &tuple::<VHeapNumber>::from_u::<V<Undefined>, Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::heap_constant::<Undefined, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                    LabelHeapNumber,
                    *const tuple<VHeapNumber>,
                    tuple<VHeapNumber>,
                    tuple<VHeapNumber>,
                    LabelBaseHeapNumber,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    done,
                    &tuple::<VHeapNumber>::from_u::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number(
                        this, input_f64,
                    )),
                );
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<LabelHeapNumber, tuple_2<bool, VHeapNumber>, LabelBaseHeapNumber>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                V::<UnionHeapNumberBigInt_2>::from_v_heap_number_union(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                V::<UnionHeapNumberBigInt_2>::from_v_smi(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                >::tag_smi_assembler(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<
                        UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                    >(input)),
                ))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                rt::object!(
                    Label<Boolean>,
                    done = Label::<Boolean>::construct::<
                        MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(V::<WordWithBits<32>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<V<Boolean>>::from_u::<V<True>, True>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::heap_constant::<True, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<V<Boolean>>::from_u::<V<False>, False>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::heap_constant::<False, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<Boolean>, TupleBooleanV, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                V::<UnionHeapNumberBigInt_2>::from_v_boolean(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                let input_w32 =
                    V::<WordWithBits<32>>::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => {
                        V::<UnionHeapNumberBigInt_2>::from_v_string(Self::string_from_single_char_code(
                            this,
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_and(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVWord32::from_v(input_w32),
                                ConstOrVWord32::new(0xFFFF),
                            ),
                        ))
                    }
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => {
                        V::<UnionHeapNumberBigInt_2>::from_v_string(Self::string_from_single_code_point(
                            this,
                            input_w32,
                            UnicodeEncoding::UTF32,
                        ))
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        input: V<UntaggedUnionFloat32>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        'no_change: {
            match kind {
                FloatUnaryOpKind::RoundUp
                | FloatUnaryOpKind::RoundDown
                | FloatUnaryOpKind::RoundTiesEven
                | FloatUnaryOpKind::RoundToZero => {
                    // TODO(14108): Implement for Float32.
                    if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                        break 'no_change;
                    }
                    let input_f64 = V::<FloatWithBits<64>>::cast::<UntaggedUnionFloat32>(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_constant_f64(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            4503599627370496.0E0,
                        );
                    let minus_two_52 =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_constant_f64(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            -4503599627370496.0E0,
                        );
                    if matches!(kind, FloatUnaryOpKind::RoundUp) {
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

                        rt::object!(
                            Label<FloatWithBits<64>>,
                            done = Label::<FloatWithBits<64>>::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(0.0), ConstOrVFloat64::from_v(input_f64)), BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64)), BranchHint::False), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64))), ConstOrVFloat64::from_v(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp1), ConstOrVFloat64::from_v(input_f64)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp1), ConstOrVFloat64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            } else if iteration == 0 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_if(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface::<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >::float64_equal(
                                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                                as *mut AssemblerOpInterface<
                                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                >,
                                                            ConstOrVFloat64::from_v(input_f64),
                                                            ConstOrVFloat64::new(0.0),
                                                        ),
                                                        BranchHint::False,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_else(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        ControlFlowHelperIfState<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_end_if_bytecode_handler_reducer(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                &raw mut state,
                                                            );
                                                        } else if iteration == 0 && {
                                                            bound = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_bind_if(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_less_than_or_equal(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::from_v(input_f64),
                                                                        ConstOrVFloat64::from_v(minus_two_52),
                                                                    ),
                                                                    BranchHint::False,
                                                                ),
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_goto::<
                                                                Label<FloatWithBits<64>>,
                                                                *const tuple<ConstOrVFloat64>,
                                                                TupleFloat64,
                                                                tuple<ConstOrVFloat64>,
                                                                LabelBaseFloat64,
                                                            >(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                done,
                                                                &tuple::<ConstOrVFloat64>::from_u::<
                                                                    V<FloatWithBits<64>>,
                                                                    FloatWithBits<64>,
                                                                >(
                                                                    input_f64
                                                                ),
                                                            );
                                                        } else if iteration == 1 && {
                                                            bound = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_bind_else(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::float64_sub(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConstOrVFloat64::new(-0.0),
                                                                ConstOrVFloat64::from_v(input_f64),
                                                            );
                                                            let temp2 = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::float64_sub(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                >::float64_add(
                                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                                        as *mut AssemblerOpInterface<
                                                                            ReducerBase<
                                                                                GraphEmitterBytecodeHandlerReducer,
                                                                            >,
                                                                        >,
                                                                    ConstOrVFloat64::from_v(two_52),
                                                                    ConstOrVFloat64::from_v(temp1),
                                                                )),
                                                                ConstOrVFloat64::from_v(two_52),
                                                            );
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_goto_if_not::<
                                                                Label<FloatWithBits<64>>,
                                                                *const tuple<ConstOrVFloat64>,
                                                                TupleFloat64,
                                                                tuple<ConstOrVFloat64>,
                                                                LabelBaseFloat64,
                                                            >(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_less_than(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::from_v(temp1),
                                                                        ConstOrVFloat64::from_v(temp2),
                                                                    ),
                                                                    BranchHint::None,
                                                                ),
                                                                done,
                                                                &tuple::<ConstOrVFloat64>::from_u::<
                                                                    V<FloatWithBits<64>>,
                                                                    FloatWithBits<64>,
                                                                >(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_sub(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::new(-0.0),
                                                                        ConstOrVFloat64::from_v(temp2),
                                                                    ),
                                                                ),
                                                            );
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(-0.0), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp2), ConstOrVFloat64::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundDown) {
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

                        rt::object!(
                            Label<FloatWithBits<64>>,
                            done = Label::<FloatWithBits<64>>::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(0.0), ConstOrVFloat64::from_v(input_f64)), BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64)), BranchHint::False), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64))), ConstOrVFloat64::from_v(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if_not::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64), ConstOrVFloat64::from_v(temp1)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(temp1));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp1), ConstOrVFloat64::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            } else if iteration == 0 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_if(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface::<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >::float64_equal(
                                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                                as *mut AssemblerOpInterface<
                                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                >,
                                                            ConstOrVFloat64::from_v(input_f64),
                                                            ConstOrVFloat64::new(0.0),
                                                        ),
                                                        BranchHint::False,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_else(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(
                                                        ControlFlowHelperIfState<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >
                                                    );
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_end_if_bytecode_handler_reducer(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                &raw mut state,
                                                            );
                                                        } else if iteration == 0 && {
                                                            bound = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_bind_if(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_less_than_or_equal(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::from_v(input_f64),
                                                                        ConstOrVFloat64::from_v(minus_two_52),
                                                                    ),
                                                                    BranchHint::False,
                                                                ),
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_goto::<
                                                                Label<FloatWithBits<64>>,
                                                                *const tuple<ConstOrVFloat64>,
                                                                TupleFloat64,
                                                                tuple<ConstOrVFloat64>,
                                                                LabelBaseFloat64,
                                                            >(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                done,
                                                                &tuple::<ConstOrVFloat64>::from_u::<
                                                                    V<FloatWithBits<64>>,
                                                                    FloatWithBits<64>,
                                                                >(
                                                                    input_f64
                                                                ),
                                                            );
                                                        } else if iteration == 1 && {
                                                            bound = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_bind_else(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                &raw mut state,
                                                            )
                                                                as i32;
                                                            bound
                                                        } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::float64_sub(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConstOrVFloat64::new(-0.0),
                                                                ConstOrVFloat64::from_v(input_f64),
                                                            );
                                                            let temp2 = AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::float64_sub(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                >::float64_add(
                                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                                        as *mut AssemblerOpInterface<
                                                                            ReducerBase<
                                                                                GraphEmitterBytecodeHandlerReducer,
                                                                            >,
                                                                        >,
                                                                    ConstOrVFloat64::from_v(two_52),
                                                                    ConstOrVFloat64::from_v(temp1),
                                                                )),
                                                                ConstOrVFloat64::from_v(two_52),
                                                            );
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_goto_if_not::<
                                                                Label<FloatWithBits<64>>,
                                                                *const tuple<ConstOrVFloat64>,
                                                                TupleFloat64,
                                                                tuple<ConstOrVFloat64>,
                                                                LabelBaseFloat64,
                                                            >(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                ConditionWithHint::new(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_less_than(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::from_v(temp2),
                                                                        ConstOrVFloat64::from_v(temp1),
                                                                    ),
                                                                    BranchHint::None,
                                                                ),
                                                                done,
                                                                &tuple::<ConstOrVFloat64>::from_u::<
                                                                    V<FloatWithBits<64>>,
                                                                    FloatWithBits<64>,
                                                                >(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_sub(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::new(-0.0),
                                                                        ConstOrVFloat64::from_v(temp2),
                                                                    ),
                                                                ),
                                                            );
                                                            AssemblerOpInterface::<
                                                                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                            >::control_flow_helper_goto::<
                                                                Label<FloatWithBits<64>>,
                                                                *const tuple<ConstOrVFloat64>,
                                                                TupleFloat64,
                                                                tuple<ConstOrVFloat64>,
                                                                LabelBaseFloat64,
                                                            >(
                                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                                    as *mut AssemblerOpInterface<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >,
                                                                done,
                                                                &tuple::<ConstOrVFloat64>::from_u::<
                                                                    V<FloatWithBits<64>>,
                                                                    FloatWithBits<64>,
                                                                >(
                                                                    AssemblerOpInterface::<
                                                                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                    >::float64_sub(
                                                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                                                            as *mut AssemblerOpInterface<
                                                                                ReducerBase<
                                                                                    GraphEmitterBytecodeHandlerReducer,
                                                                                >,
                                                                            >,
                                                                        ConstOrVFloat64::new(-1.0),
                                                                        ConstOrVFloat64::from_v(temp2),
                                                                    ),
                                                                ),
                                                            );
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundTiesEven) {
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

                        rt::object!(
                            Label<FloatWithBits<64>>,
                            done = Label::<FloatWithBits<64>>::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        let value =
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_round_down(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(input_f64),
                            );
                        let temp1 =
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(input_f64),
                                ConstOrVFloat64::from_v(value),
                            );
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp1), ConstOrVFloat64::new(0.5)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(0.5), ConstOrVFloat64::from_v(temp1)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value), ConstOrVFloat64::new(1.0))));
                        let temp2 =
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_mod(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                                ConstOrVFloat64::from_v(value),
                                ConstOrVFloat64::new(2.0),
                            );
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp2), ConstOrVFloat64::new(0.0)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(value));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value), ConstOrVFloat64::new(1.0))));
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v_float64(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundToZero) {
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

                        rt::object!(
                            Label<FloatWithBits<64>>,
                            done = Label::<FloatWithBits<64>>::construct::<
                                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(0.0), ConstOrVFloat64::from_v(input_f64)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64)), BranchHint::False), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(input_f64))), ConstOrVFloat64::from_v(two_52));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64), ConstOrVFloat64::from_v(temp1)), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp1), ConstOrVFloat64::new(1.0))));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(temp1));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64), ConstOrVFloat64::new(0.0)), BranchHint::False), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(input_f64), ConstOrVFloat64::from_v(minus_two_52)), BranchHint::False), done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(input_f64));
                                    let temp1 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(-0.0), ConstOrVFloat64::from_v(input_f64));
                                    let temp2 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(two_52), ConstOrVFloat64::from_v(temp1))), ConstOrVFloat64::from_v(two_52));
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            } else if iteration == 0 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_if(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterface::<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >::float64_less_than(
                                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                                as *mut AssemblerOpInterface<
                                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                                >,
                                                            ConstOrVFloat64::from_v(temp1),
                                                            ConstOrVFloat64::from_v(temp2),
                                                        ),
                                                        BranchHint::None,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(-0.0), ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(temp2), ConstOrVFloat64::new(1.0))))));
                                            } else if iteration == 1 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_else(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::new(-0.0), ConstOrVFloat64::from_v(temp2))));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v_float64(result);
                    }
                    unreachable!();
                }
                _ => {}
            }
        }
        V::from_op_index(UniformReducerAdapterBytecodeHandlerReducer::reduce_float_unary_float(
            this as *mut UniformReducerAdapterBytecodeHandlerReducer,
            input,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn string_from_single_char_code(this: *mut Self, code: V<WordWithBits<32>>) -> V<String> {
        rt::object!(
            Label<String>,
            done = Label::<String>::construct::<
                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                AssemblerBytecodeHandlerReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the {code} is a one byte character.
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(code), ConstOrVWord32::new(String::MAX_ONE_BYTE_CHAR_CODE as u32)), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Load the string for the {code} directly from the roots table.
                    let index = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, code);
                    let entry = V::<String>::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                    >::load_off_heap_optional_op_index(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_root_register(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        ),
                        OptionalOpIndex::from_op_index(index.base),
                        IsolateData::root_slot_offset(RootIndex::FirstSingleCharacterString),
                        MemoryRepresentation::uncompressed_tagged_pointer(),
                    ));
                    // Use the {entry} from the {table}.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                        Label<String>,
                        *const tuple<V<String>>,
                        tuple<V<String>>,
                        tuple<V<String>>,
                        LabelBase<false, String>,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        done,
                        &tuple::<V<String>>::from_u_2(entry),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let mut string = Self::allocate_seq_two_byte_string(this, 1, AllocationType::Young);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_element::<
                        SeqTwoByteString,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        &raw mut string,
                        &AccessBuilderTS::for_seq_two_byte_string_character(),
                        ConstOrVWord64::new(0),
                        code,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
                        Label<String>,
                        *const tuple<V<String>>,
                        tuple<V<String>>,
                        tuple<V<String>>,
                        LabelBase<false, String>,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        done,
                        &tuple::<V<String>>::from_u::<V<SeqTwoByteString>, SeqTwoByteString>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                        >::finish_initialization::<
                            SeqTwoByteString,
                        >(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            &raw mut string,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
                Label<String>,
                TupleStringV,
                LabelBase<false, String>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn string_from_single_code_point(
        this: *mut Self,
        codepoint: V<WordWithBits<32>>,
        encoding: UnicodeEncoding,
    ) -> V<String> {
        rt::object!(
            Label<String>,
            done = Label::<String>::construct::<
                MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
                AssemblerBytecodeHandlerReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the input is a single code unit.
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
            Label<String>,
            *const tuple<V<String>>,
            tuple<V<String>>,
            tuple<V<String>>,
            LabelBase<false, String>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::uint32_less_than(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(codepoint),
                    ConstOrVWord32::new(0x10000),
                ),
                BranchHint::True,
            ),
            done,
            &tuple::<V<String>>::from_u_2(Self::string_from_single_char_code(this, codepoint)),
        );
        let code: V<WordWithBits<32>> = match encoding {
            UnicodeEncoding::UTF16 => codepoint,
            UnicodeEncoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        0xD800 - (0x10000 >> 10),
                    );
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVWord32::from_v(codepoint), ConstOrVWord32::new(10))), ConstOrVWord32::from_v(lead_offset));
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_add(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_and(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::from_v(codepoint),
                            ConstOrVWord32::new(0x3FF),
                        ),
                    ),
                    ConstOrVWord32::new(0xDC00),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_or(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_shift_left(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                            ConstOrVWord32::from_v(trail),
                            ConstOrVWord32::new(16),
                        ),
                    ),
                    ConstOrVWord32::from_v(lead),
                )
            }
        };
        let mut string = Self::allocate_seq_two_byte_string(this, 2, AllocationType::Young);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::for_seq_two_byte_string_character();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_element::<SeqTwoByteString>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut string,
            &raw const access,
            ConstOrVWord64::new(0),
            code,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            Label<String>,
            *const tuple<V<String>>,
            tuple<V<String>>,
            tuple<V<String>>,
            LabelBase<false, String>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            &tuple::<V<String>>::from_u::<V<SeqTwoByteString>, SeqTwoByteString>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            >::finish_initialization::<
                SeqTwoByteString,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                &raw mut string,
            )),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
                Label<String>,
                TupleStringV,
                LabelBase<false, String>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn allocate_seq_two_byte_string(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized<SeqTwoByteString> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"AllocateSeqTwoByteString".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_810_VALUE.p() }),
            ),
        );
        // Allocate a new string object.
        let mut string =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::allocate::<SeqTwoByteString>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConstOrVWord64::new(SeqTwoByteString::size_for(length as i32) as usize),
                type_,
                AllocationAlignment::TaggedAligned,
            );
        // Set padding to 0.
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut string,
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_constant_i32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                0,
            )
            .base,
            MemoryRepresentation::uint32(),
            WriteBarrierKind::NoWriteBarrier,
            SeqTwoByteString::size_for(length as i32).wrapping_sub(OBJECT_ALIGNMENT as i32),
        );
        // Initialize remaining fields.
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field_object::<
            SeqTwoByteString,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut string,
            &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier),
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::seq_two_byte_string_map_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field::<
            SeqTwoByteString,
            String,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut string,
            &AccessBuilderTS::for_string_length(),
            ConstOrVWord32::new(length),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field::<
            SeqTwoByteString,
            Name,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut string,
            &AccessBuilderTS::for_name_raw_hash_field(),
            ConstOrVWord32::new(Name::EMPTY_HASH_FIELD as u32),
        );
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    /// Pass {bitfield} = {digit} = OpIndex::invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn allocate_bigint(
        this: *mut Self,
        bitfield: V<WordWithBits<32>>,
        digit: V<WordWithBits<64>>,
    ) -> V<BigInt> {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let map =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::heap_constant::<Map, (), (), ()>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                FactoryBase::<Factory>::bigint_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>),
            );
        let mut bigint = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::allocate::<
            FreshlyAllocatedBigInt,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConstOrVWord64::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int_ptr_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    BigInt::size_for(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize,
                ),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field_field_access::<
            FreshlyAllocatedBigInt,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut bigint,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            V::<Any>::from_v_map(map),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field_field_access::<
            FreshlyAllocatedBigInt,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &raw mut bigint,
            &AccessBuilder::for_bigint_bitfield(),
            V::<Any>::from_v_word32_word_with_bits(if bitfield.base.valid() {
                bitfield
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ZERO_BITFIELD,
                )
            }),
        );
        if digit.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::initialize_field_field_access::<
                FreshlyAllocatedBigInt,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                &raw mut bigint,
                &AccessBuilder::for_bigint_least_significant_digit64(),
                V::<Any>::from_v_word64_word_with_bits(digit),
            );
        }
        V::cast::<FreshlyAllocatedBigInt>(
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::finish_initialization::<
                FreshlyAllocatedBigInt,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                &raw mut bigint,
            ),
        )
    }

    #[inline]
    pub unsafe fn tag_smi_or_overflow(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        overflow: *mut Label_2,
        done: *mut LabelNumber,
    ) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::int32_add_check_overflow(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConstOrVWord32::from_v(input),
            ConstOrVWord32::from_v(input),
        );
        let check = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::projection_word32_2::<1>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            add,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConditionWithHint::new(check, BranchHint::False),
            overflow,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            LabelNumber,
            *const tuple<VNumber>,
            tuple<VNumber>,
            tuple<VNumber>,
            LabelBaseNumber,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            &tuple::<VNumber>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            >::bitcast_word32_to_smi_assembler(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::projection_word32_2::<0>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    add,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn allocate_heap_number(this: *mut Self, value: V<FloatWithBits<64>>) -> V<HeapNumber> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::allocate_heap_number_with_value(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            value,
            (*this).factory,
        )
    }
}
