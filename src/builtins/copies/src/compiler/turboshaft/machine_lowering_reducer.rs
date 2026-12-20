// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV, tuple_0};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitField};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, HOLE_NAN_UPPER32, MAX_SAFE_INTEGER, UNDEFINED_NAN_UPPER32,
    UnicodeEncoding,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MINUS_ZERO_BITS, MINUS_ZERO_HI_BITS, MINUS_ZERO_LO_BITS};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, ConditionWithHint,
    ControlFlowHelperIfStateBytecodeHandlerReducer, EmitProjectionReducer, Label, LabelBase, LabelBaseLikelyness,
    LabelBase_2, LabelHeapNumber,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, Float, Float32, Float64, OptionalV, Untagged, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{MachineLoweringReducer, ZERO_BITFIELD};
use crate::src::compiler::turboshaft::operations::{
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, FloatUnaryOp,
    FloatUnaryOpKind, NumericKind,
};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_eq_impl_input_interpretation;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::map::Map;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSPrimitive, Number, Union};

impl MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn reduce_float_is(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<Float32>::cast::<Float>(value);
                    let diff = AssemblerOpInterfaceBytecodeHandlerReducer::float32_sub::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                    );
                    return AssemblerOpInterfaceBytecodeHandlerReducer::float32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(diff),
                        ConstOrV::<Float32, f32>::from_v(diff),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        let value_f64 = V::<Float64>::cast::<Float>(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value_f64),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32),
                        ),
                    ),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value_f64),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32),
                        ),
                    ),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(hi),
                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(hi),
                            ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32),
                        ),
                    ),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Finite => {
                let diff = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::from_v(diff),
                )
            }
            NumericKind::Integer => {
                let trunc = AssemblerOpInterfaceBytecodeHandlerReducer::float64_round_to_zero::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(trunc),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::new(0.0),
                )
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let trunc = AssemblerOpInterfaceBytecodeHandlerReducer::float64_round_to_zero::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(trunc),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(diff),
                            ConstOrV::<Float64, f64>::new(0.0),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                let in_range = AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::float64_abs::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(trunc),
                    )),
                    ConstOrV::<Float64, f64>::new(MAX_SAFE_INTEGER),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(in_range),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceBytecodeHandlerReducer::truncate_float64_to_int32_overflow_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(
                                AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(v32),
                                ),
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                LabelBase<false, Word32>,
                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                TupleV<V<Word32>>,
                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(value_f64),
                                            ),
                                        ),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceBytecodeHandlerReducer::truncate_float64_to_int32_overflow_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(
                                AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(v32),
                                ),
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Checking -0.
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                LabelBase<false, Word32>,
                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                TupleV<V<Word32>>,
                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(value_f64),
                                            ),
                                        ),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let add = AssemblerOpInterfaceBytecodeHandlerReducer::int32_add_check_overflow_3::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(v32),
                    ConstOrV::<Word32, u32>::from_v(v32),
                );
                let overflow = AssemblerOpInterfaceBytecodeHandlerReducer::projection_word32_2::<1>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    add,
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(overflow, BranchHint::None),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 = AssemblerOpInterfaceBytecodeHandlerReducer::bitcast_float64_to_word64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(value64),
                        ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                            >,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo = AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_low_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1_2,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value_lo),
                                ConstOrV::<Word32, u32>::new(MINUS_ZERO_LO_BITS as u32),
                            ),
                            BranchHint::None,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                    );
                    let value_hi = AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1_2,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value_hi),
                                ConstOrV::<Word32, u32>::new(MINUS_ZERO_HI_BITS as u32),
                            ),
                        ),
                    );
                    let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(diff),
                    ConstOrV::<Word32, u32>::new(0),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                let input_w64 = V::<Word64>::cast::<Untagged>(input);
                rt::object!(
                    Label<LabelBase<false, BigInt>>,
                    done = Label::<LabelBase<false, BigInt>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, BigInt>,
                    *const TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                        this,
                        V::<Word32>::invalid(),
                        V::<Word64>::invalid(),
                    )),
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterfaceBytecodeHandlerReducer::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::new(BitField::<u32, 8, 24, u32>::encode::<
                            { BitField::<u32, 8, 24, u32>::MAX },
                            { BIT_FIELD_SHIFT_8 },
                        >(1)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceBytecodeHandlerReducer::truncate_word64_to_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::word64_shift_right_logical(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ConstOrV::<Word32, u32>::new((63 - BIT_FIELD_SHIFT_0) as u32),
                                    ),
                                ),
                            ),
                        ),
                    );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterfaceBytecodeHandlerReducer::word64_shift_right_arithmetic(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(input_w64),
                        ConstOrV::<Word32, u32>::new(63),
                    );
                    let absolute_value = AssemblerOpInterfaceBytecodeHandlerReducer::word64_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceBytecodeHandlerReducer::word64_bitwise_xor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(input_w64),
                                ConstOrV::<Word64, usize>::from_v(sign_mask),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(sign_mask),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        (),
                        (),
                        (),
                        List1_2,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(this, bitfield, absolute_value)),
                    );
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        (),
                        (),
                        (),
                        List1_2,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                            this,
                            AssemblerOpInterfaceBytecodeHandlerReducer::word32_constant_number_builtins_reducer(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                bitfield,
                            ),
                            input_w64,
                        )),
                    );
                }
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, BigInt>,
                        TupleBoolV<V<BigInt>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<BigInt>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v::<Smi>(AssemblerOpInterfaceBytecodeHandlerReducer::tag_smi::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(input_w32),
                            ));
                        }
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            overflow = Label::<LabelBase_2<false>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        Self::tag_smi_or_overflow(this, input_w32, overflow, done);
                        let is_bound_979 = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase_2<false>,
                            TupleBool,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            overflow,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                        if is_bound_979 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Number>,
                                *const TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                                    Self::allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                        this,
                                        AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(input_w32),
                                        ),
                                    ),
                                ),
                            );
                        }
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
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
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::uint32_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                    ConstOrV::<Word32, u32>::new(Smi::MAX_VALUE as u32),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                                AssemblerOpInterfaceBytecodeHandlerReducer::tag_smi::<(), (), (), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerBytecodeHandlerReducer,
                                List1_2,
                            >(
                                this,
                                AssemblerOpInterfaceBytecodeHandlerReducer::change_uint32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                ),
                            )),
                        );
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            outside_smi_range = Label::<LabelBase_2<false>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this,
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        let v32 = AssemblerOpInterfaceBytecodeHandlerReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                        );
                        let v64 = AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_int64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(v32),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                            LabelBase_2<false>,
                            tuple_0,
                            tuple_0,
                            tuple_0,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::word64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(v64),
                                    ConstOrV::<Word64, usize>::from_v(input_w64),
                                ),
                                BranchHint::None,
                            ),
                            outside_smi_range,
                            rt::zeroed!(tuple_0),
                        );
                        Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                        let is_bound_1016 = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase_2<false>,
                            TupleBool,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            outside_smi_range,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                        if is_bound_1016 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Number>,
                                *const TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                                    Self::allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                        this,
                                        AssemblerOpInterfaceBytecodeHandlerReducer::change_int64_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ),
                                    ),
                                ),
                            );
                        }
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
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
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::uint64_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(input_w64),
                                    ConstOrV::<Word64, usize>::new(Smi::MAX_VALUE as usize),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                                AssemblerOpInterfaceBytecodeHandlerReducer::tag_smi::<(), (), (), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::truncate_word64_to_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ),
                                    ),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerBytecodeHandlerReducer,
                                List1_2,
                            >(
                                this,
                                AssemblerOpInterfaceBytecodeHandlerReducer::change_int64_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(input_w64),
                                ),
                            )),
                        );
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else {
                    let input_f64 = V::<Float64>::cast::<Untagged>(input);
                    rt::object!(
                        Label<LabelBase<false, Number>>,
                        done = Label::<LabelBase<false, Number>>::construct::<
                            MachineLoweringReducer<
                                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                            >,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase_2<false>>,
                        outside_smi_range = Label::<LabelBase_2<false>>::construct::<
                            MachineLoweringReducer<
                                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                            >,
                            AssemblerBytecodeHandlerReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = AssemblerOpInterfaceBytecodeHandlerReducer::truncate_float64_to_int32_overflow_undefined(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(input_f64),
                    );
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                ConstOrV::<Float64, f64>::from_v(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_float64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32),
                                    ),
                                ),
                            ),
                            BranchHint::None,
                        ),
                        outside_smi_range,
                        rt::zeroed!(tuple_0),
                    );
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word32, u32>::from_v(v32),
                                                ConstOrV::<Word32, u32>::new(0),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_0));
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                    let is_bound_1062 = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        outside_smi_range,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                    if is_bound_1062 {
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerBytecodeHandlerReducer,
                                List1_2,
                            >(
                                this, input_f64
                            )),
                        );
                    }
                    let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Number>,
                        TupleBoolV<V<Number>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<JSPrimitive>::from_v::<Number>(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                    )
                } else {
                    V::<Float64>::cast::<Untagged>(input)
                };
                V::<JSPrimitive>::from_v::<HeapNumber>(Self::allocate_heap_number::<
                    AssemblerBytecodeHandlerReducer,
                    List1_2,
                >(this, f64_input))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                let input_f64 = V::<Float64>::cast::<Untagged>(input);
                rt::object!(
                    LabelHeapNumber,
                    done = LabelHeapNumber::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    allocate_heap_number = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::float64_is_nan::<(), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        input_f64,
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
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
                            let mut high_word = OptionalV::<Word32>::new();
                            if need_hole_check {
                                high_word = OptionalV::<Word32>::from_v(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(input_f64),
                                    ),
                                );
                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                    LabelBase<false, Union<HeapNumber, Undefined>>,
                                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_2,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(high_word.value()),
                                            ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::heap_constant_handle_2::<Undefined>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::undefined_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                );
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<Word32>::from_v(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(input_f64),
                                        ),
                                    );
                                }
                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                    LabelBase<false, Union<HeapNumber, Undefined>>,
                                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_2,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(high_word.value()),
                                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(
                                        AssemblerOpInterfaceBytecodeHandlerReducer::heap_constant_handle_2::<Undefined>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::undefined_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                );
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                    LabelBase<false, Union<HeapNumber, Undefined>>,
                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                        Self::allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(this, input_f64),
                    ),
                );
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Union<HeapNumber, Undefined>>,
                        TupleBoolV<V<Union<HeapNumber, Undefined>>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Union<HeapNumber, Undefined>>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                V::<JSPrimitive>::from_v::<Smi>(AssemblerOpInterfaceBytecodeHandlerReducer::tag_smi::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                ))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<
                            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                        >,
                        AssemblerBytecodeHandlerReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(V::<Word32>::cast::<Untagged>(input), BranchHint::None),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Boolean>,
                                *const TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::heap_constant_handle_2::<True>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::true_value(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Boolean>,
                                *const TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::heap_constant_handle_2::<False>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::false_value(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                        LabelBase<false, Boolean>,
                        TupleBoolV<V<Boolean>>,
                        List1_2,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Boolean>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                let input_w32 = V::<Word32>::cast::<Untagged>(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_char_code::<
                            AssemblerBytecodeHandlerReducer,
                            List1_2,
                        >(
                            this,
                            AssemblerOpInterfaceBytecodeHandlerReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(input_w32),
                                ConstOrV::<Word32, u32>::new(0xFFFF),
                            ),
                        ))
                    }
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_code_point::<
                            AssemblerBytecodeHandlerReducer,
                            List1_2,
                        >(
                            this, input_w32, UnicodeEncoding::UTF32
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
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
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
                    let input_f64 = V::<Float64>::cast::<Float>(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_constant_f64_number_builtins_reducer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            4503599627370496.0E0,
                        );
                    let minus_two_52 =
                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_constant_f64_number_builtins_reducer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::True,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::False,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::None,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1_2,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state =
                                                        rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 =
                                                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::new(-0.0),
                                                                    ConstOrV::<Float64, f64>::from_v(input_f64),
                                                                );
                                                            let temp2 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::True,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::False,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                            ),
                                            BranchHint::None,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1_2,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state =
                                                        rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 =
                                                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::new(-0.0),
                                                                    ConstOrV::<Float64, f64>::from_v(input_f64),
                                                                );
                                                            let temp2 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if_not::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-1.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        let value = AssemblerOpInterfaceBytecodeHandlerReducer::float64_round_down::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(input_f64),
                        );
                        let temp1 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(input_f64),
                            ConstOrV::<Float64, f64>::from_v(value),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp1),
                                    ConstOrV::<Float64, f64>::new(0.5),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::new(0.5),
                                    ConstOrV::<Float64, f64>::from_v(temp1),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                    ConstOrV::<Float64, f64>::new(1.0),
                                ),
                            ),
                        );
                        let temp2 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_mod::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value),
                            ConstOrV::<Float64, f64>::new(2.0),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp2),
                                    ConstOrV::<Float64, f64>::new(0.0),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value),
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                    ConstOrV::<Float64, f64>::new(1.0),
                                ),
                            ),
                        );
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
                                >,
                                AssemblerBytecodeHandlerReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::False,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                            ),
                                            BranchHint::None,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::new(1.0),
                                            ),
                                        ),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                            ),
                                            BranchHint::False,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                    );
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1_2,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(minus_two_52),
                                            ),
                                            BranchHint::False,
                                        ),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                    );
                                    let temp1 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::new(-0.0),
                                        ConstOrV::<Float64, f64>::from_v(input_f64),
                                    );
                                    let temp2 = AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceBytecodeHandlerReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceBytecodeHandlerReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1_2,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            ConstOrV::<Float64, f64>::new(-0.0),
                                                            ConstOrV::<Float64, f64>::from_v(
                                                                AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::from_v(temp2),
                                                                    ConstOrV::<Float64, f64>::new(1.0),
                                                                ),
                                                            ),
                                                        ),
                                                    ),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1_2,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                                        AssemblerOpInterfaceBytecodeHandlerReducer::float64_sub::<
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            ConstOrV::<Float64, f64>::new(-0.0),
                                                            ConstOrV::<Float64, f64>::from_v(temp2),
                                                        ),
                                                    ),
                                                );
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1_2,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
                    }
                    unreachable!();
                }
                _ => {}
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_float_unary_float(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer>,
            input,
            kind,
            rep,
        ))
    }

    /// Pass {bitfield} = {digit} = OpIndex::invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn allocate_bigint(this: *mut Self, bitfield: V<Word32>, digit: V<Word64>) -> V<BigInt> {
        if AssemblerBytecodeHandlerReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let map = AssemblerOpInterfaceBytecodeHandlerReducer::heap_constant_handle_2::<Map>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<Factory>::bigint_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>),
        );
        let mut bigint = AssemblerOpInterfaceBytecodeHandlerReducer::allocate_3::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BigInt::size_for(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(map),
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_bigint_bitfield(),
            V::<Any>::from_v::<Word32>(if bitfield.base.valid() {
                bitfield
            } else {
                AssemblerOpInterfaceBytecodeHandlerReducer::word32_constant_number_builtins_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ZERO_BITFIELD,
                )
            }),
        );
        if digit.base.valid() {
            AssemblerOpInterfaceBytecodeHandlerReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut bigint,
                &AccessBuilder::for_bigint_least_significant_digit64(),
                V::<Any>::from_v::<Word64>(digit),
            );
        }
        V::cast::<FreshlyAllocatedBigInt>(AssemblerOpInterfaceBytecodeHandlerReducer::finish_initialization::<
            FreshlyAllocatedBigInt,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut bigint
        ))
    }

    #[inline]
    pub unsafe fn tag_smi_or_overflow(
        this: *mut Self,
        input: V<Word32>,
        overflow: *mut Label<LabelBase_2<false>>,
        done: *mut Label<LabelBase<false, Number>>,
    ) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterfaceBytecodeHandlerReducer::int32_add_check_overflow_3::<(), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(input),
            ConstOrV::<Word32, u32>::from_v(input),
        );
        let check = AssemblerOpInterfaceBytecodeHandlerReducer::projection_word32_2::<1>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            add,
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(check, BranchHint::False),
            overflow,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
            LabelBase<false, Number>,
            *const TupleV<V<Number>>,
            TupleV<V<Number>>,
            TupleV<V<Number>>,
            (),
            (),
            (),
            (),
            List1_2,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceBytecodeHandlerReducer::bitcast_word32_to_smi_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceBytecodeHandlerReducer::projection_word32_2::<0>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        add,
                    ),
                ),
            ),
        );
    }
}
