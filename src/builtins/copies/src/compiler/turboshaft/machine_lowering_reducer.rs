// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional_2;
use crate::lib::tuple::TupleV;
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
use crate::src::compiler::turboshaft::define_assembler_macros::{
    goto, goto_4, goto_5, goto_if, goto_if_2, goto_if_3, goto_if_not, goto_if_not_2,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, Float, Float32, Float64, OptionalV, Untagged, V, Word32, Word64};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{MachineLoweringReducer, ZERO_BITFIELD};
use crate::src::compiler::turboshaft::operations::{
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, FloatUnaryOp,
    FloatUnaryOpKind, NumericKind,
};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSPrimitive, Number, Union};
use rt::{Place as _, Ptr, Text as _};

impl MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>::construct_assembler(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().factory = if !self.isolate.is_null() { self.isolate.factory() } else { Ptr::null() };
        self.m().broker = self.asm().data().broker();
        self.m().undetectable_objects_protector = optional_2::<bool>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_float_is(&self, value: V<Float>, kind: NumericKind, rep: FloatRepresentation) -> V<Word32> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<Float32>::cast(value);
                    let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .float32_sub(ConstOrV::from_v(value_f32), ConstOrV::from_v(value_f32));
                    return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .float32_equal(ConstOrV::from_v(diff), ConstOrV::from_v(diff));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        // DCHECK_EQ(rep, FloatRepresentation::Float64());
        let value_f64 = V::<Float64>::cast(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_extract_high_word32(<ConstOrV<Float64, f64>>::from_v(value_f64))), <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_extract_high_word32(<ConstOrV<Float64, f64>>::from_v(value_f64))), <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(value_f64),
                                <ConstOrV<Float64, f64>>::from_v(value_f64)
                            ),
                        BranchHint::True
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_extract_high_word32(ConstOrV::from_v(value_f64));
                goto_if_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .word32_equal(ConstOrV::from_v(hi), <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32)),
                        BranchHint::None
                    ),
                    done,
                    1,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(hi), <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Finite => {
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(value_f64));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_equal(ConstOrV::from_v(diff), ConstOrV::from_v(diff))
            }
            NumericKind::Integer => {
                let trunc = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_round_to_zero(ConstOrV::from_v(value_f64));
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(trunc));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_equal(ConstOrV::from_v(diff), <ConstOrV<Float64, f64>>::new(0.0))
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let trunc = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_round_to_zero(ConstOrV::from_v(value_f64));
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_sub(ConstOrV::from_v(value_f64), ConstOrV::from_v(trunc));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(ConstOrV::from_v(diff), <ConstOrV<Float64, f64>>::new(0.0)),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                let in_range = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_less_than_or_equal(
                        ConstOrV::from_v(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .float64_abs(ConstOrV::from_v(trunc)),
                        ),
                        <ConstOrV<Float64, f64>>::new(MAX_SAFE_INTEGER),
                    );
                goto!(self, done, in_range, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(value_f64));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(
                                ConstOrV::from_v(value_f64),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .change_int32_to_float64(ConstOrV::from_v(v32))
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        // Checking -0.
                        goto_if_2!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(value_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                BranchHint::None
                            ),
                            done,
                            0,
                            AssemblerOpInterfaceBytecodeHandlerReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                goto_4!(self, done, 1, AssemblerOpInterfaceBytecodeHandlerReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(value_f64));
                goto_if_not_2!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_equal(
                                ConstOrV::from_v(value_f64),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .change_int32_to_float64(ConstOrV::from_v(v32))
                                )
                            ),
                        BranchHint::None
                    ),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        // Checking -0.
                        goto_if_2!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(value_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                BranchHint::None
                            ),
                            done,
                            0,
                            AssemblerOpInterfaceBytecodeHandlerReducer
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let add = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .int32_add_check_overflow(ConstOrV::from_v(v32), ConstOrV::from_v(v32));
                let overflow = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .projection::<1, _, 32>(add);
                goto_if_2!(
                    self,
                    ConditionWithHint::new(overflow, BranchHint::None),
                    done,
                    0,
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                goto_4!(self, done, 1, AssemblerOpInterfaceBytecodeHandlerReducer);
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .bitcast_float64_to_word64(ConstOrV::from_v(value_f64));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word64_equal(
                        ConstOrV::from_v(value64),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_machine_lowering_reducer(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_extract_low_word32(ConstOrV::from_v(value_f64));
                    goto_if_not_2!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .word32_equal(
                                    ConstOrV::from_v(value_lo),
                                    <ConstOrV<Word32, u32>>::new(MINUS_ZERO_LO_BITS as u32)
                                ),
                            BranchHint::None
                        ),
                        done,
                        0,
                        AssemblerOpInterfaceBytecodeHandlerReducer
                    );
                    let value_hi =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_extract_high_word32(ConstOrV::from_v(value_f64));
                    goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word32_equal(<ConstOrV<Word32, u32>>::from_v(value_hi), <ConstOrV<Word32, u32>>::new(MINUS_ZERO_HI_BITS as u32)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .float64_equal(ConstOrV::from_v(value_f64), ConstOrV::from_v(value_f64));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .word32_equal(ConstOrV::from_v(diff), <ConstOrV<Word32, u32>>::new(0))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        &self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                // DCHECK(Is64());
                // DCHECK_EQ(input_rep, RegisterRepresentation::word64());
                let input_w64 = V::<Word64>::cast(input);
                rt::object!(
                    done = Label::<LabelBase<false, BigInt>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .word64_equal(
                                ConstOrV::from_v(input_w64),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new(0)
                            ),
                        BranchHint::None
                    ),
                    done,
                    self.allocate_bigint(V::invalid(), V::invalid()),
                    AssemblerOpInterfaceBytecodeHandlerReducer
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .word32_bitwise_or(
                                <ConstOrV<Word32, u32>>::new(BitField::<u32, 8, 24, u32>::encode::<
                                    { BitField::<u32, 8, 24, u32>::MAX },
                                    { BIT_FIELD_SHIFT_8 },
                                >(1)),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .truncate_word64_to_word32(ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .word64_shift_right_logical(
                                            ConstOrV::from_v(input_w64),
                                            <ConstOrV<Word32, u32>>::new((63 - BIT_FIELD_SHIFT_0) as u32),
                                        ),
                                    )),
                                ),
                            );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .word64_shift_right_arithmetic(
                                ConstOrV::from_v(input_w64),
                                <ConstOrV<Word32, u32>>::new(63),
                            );
                    let absolute_value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .word64_sub(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .word64_bitwise_xor(ConstOrV::from_v(input_w64), ConstOrV::from_v(sign_mask)),
                                ),
                                ConstOrV::from_v(sign_mask),
                            );
                    goto!(
                        self,
                        done,
                        self.allocate_bigint(bitfield, absolute_value),
                        AssemblerOpInterfaceBytecodeHandlerReducer
                    );
                } else {
                    // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Unsigned);
                    let bitfield: u32 = 256;
                    goto!(
                        self,
                        done,
                        self.allocate_bigint(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .word32_constant(bitfield),
                            input_w64
                        ),
                        AssemblerOpInterfaceBytecodeHandlerReducer
                    );
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_bigint(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v_smi(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .tag_smi(ConstOrV::from_v(input_w32)),
                            );
                        }
                        // DCHECK(smi_values_are31_bits());
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            overflow = Label::<LabelBase_2<false>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        self.tag_smi_or_overflow::<AssemblerBytecodeHandlerReducer, List1_2>(input_w32, overflow, done);
                        let is_bound_1001 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_label(overflow, SourceLocation::current_if_debug())
                                .parts()
                                .0;
                        if is_bound_1001 {
                            goto_5!(
                                self,
                                done,
                                self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(input_w32))
                                )
                            );
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    } else {
                        let _cmp =
                            matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .uint32_less_than_or_equal(
                                        ConstOrV::from_v(input_w32),
                                        <ConstOrV<Word32, u32>>::new(Smi::MAX_VALUE as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Number>>::from_value_2::<_, Smi>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(input_w32)),
                                )),
                            );
                        goto_5!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .change_uint32_to_float64(<ConstOrV<Word32, u32>>::from_v(input_w32))
                            )
                        );
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            outside_smi_range =
                                Label::<LabelBase_2<false>>::construct_graph_emitter_machine_lowering_reducer(
                                    self.p(),
                                    LabelBaseLikelyness::Unknown,
                                    SourceLocation::current_if_debug()
                                )
                        );
                        let v32 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .truncate_word64_to_word32(ConstOrV::from_v(input_w64));
                        let v64 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .change_int32_to_int64(ConstOrV::from_v(v32));
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .word64_equal(ConstOrV::from_v(v64), ConstOrV::from_v(input_w64)),
                                BranchHint::None
                            ),
                            outside_smi_range,
                            AssemblerOpInterfaceBytecodeHandlerReducer
                        );
                        self.tag_smi_or_overflow::<AssemblerBytecodeHandlerReducer, List1_2>(
                            v32,
                            outside_smi_range,
                            done,
                        );
                        let is_bound_1038 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_label(outside_smi_range, SourceLocation::current_if_debug())
                                .parts()
                                .0;
                        if is_bound_1038 {
                            goto_5!(
                                self,
                                done,
                                self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .change_int64_to_float64(ConstOrV::<
                                        Word64,
                                        usize,
                                        optional_2<usize>,
                                    >::from_v(
                                        input_w64
                                    ))
                                )
                            );
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    } else {
                        let _cmp =
                            matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            done = Label::<LabelBase<false, Number>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_goto_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .uint64_less_than_or_equal(
                                        ConstOrV::from_v(input_w64),
                                        ConstOrV::<Word64, usize, optional_2<usize>>::new(Smi::MAX_VALUE as usize),
                                    ),
                                    BranchHint::None,
                                ),
                                done,
                                Ptr::to(&mut TupleV::<V<Number>>::from_value_2::<_, Smi>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .tag_smi(<ConstOrV<Word32, u32>>::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .truncate_word64_to_word32(ConstOrV::<
                                            Word64,
                                            usize,
                                            optional_2<usize>,
                                        >::from_v(
                                            input_w64
                                        )),
                                    )),
                                )),
                            );
                        goto_5!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .change_int64_to_float64(ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                        input_w64
                                    ))
                            )
                        );
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        V::<JSPrimitive>::from_v_number(result)
                    }
                } else {
                    // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    rt::object!(
                        done = Label::<LabelBase<false, Number>>::construct_graph_emitter_machine_lowering_reducer(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        outside_smi_range =
                            Label::<LabelBase_2<false>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                    );
                    let v32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .truncate_float64_to_int32_overflow_undefined(ConstOrV::from_v(input_f64));
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .float64_equal(
                                    ConstOrV::from_v(input_f64),
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .change_int32_to_float64(ConstOrV::from_v(v32))
                                    )
                                ),
                            BranchHint::None
                        ),
                        outside_smi_range,
                        AssemblerOpInterfaceBytecodeHandlerReducer
                    );
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .word32_equal(
                                        <ConstOrV<Word32, u32>>::from_v(v32),
                                        <ConstOrV<Word32, u32>>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            )
                        {
                            goto_if!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .int32_less_than(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_extract_high_word32(ConstOrV::from_v(input_f64))
                                        ),
                                        <ConstOrV<Word32, u32>>::new(0)
                                    ),
                                    BranchHint::None
                                ),
                                outside_smi_range,
                                AssemblerOpInterfaceBytecodeHandlerReducer
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_end_if(state.p());
                    }
                    self.tag_smi_or_overflow::<AssemblerBytecodeHandlerReducer, List1_2>(v32, outside_smi_range, done);
                    let is_bound_1084 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_bind_label(outside_smi_range, SourceLocation::current_if_debug())
                            .parts()
                            .0;
                    if is_bound_1084 {
                        goto_5!(
                            self,
                            done,
                            self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(input_f64)
                        );
                    }
                    let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                        .parts()
                        .1;
                    V::<JSPrimitive>::from_v_number(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .change_int32_to_float64(ConstOrV::from_v(V::<Word32>::cast(input)))
                } else {
                    V::<Float64>::cast(input)
                };
                V::<JSPrimitive>::from_v_heap_number(
                    self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(f64_input),
                )
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                let input_f64 = V::<Float64>::cast(input);
                // DCHECK_EQ(input_interpretation, any_of(ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrHole,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefined,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefinedOrHole));
                rt::object!(
                    done = LabelHeapNumber::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                rt::object!(
                    allocate_heap_number =
                        Label::<LabelBase_2<false>>::construct_graph_emitter_machine_lowering_reducer(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .float64_is_nan(input_f64),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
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
                            high_word = OptionalV::from_v(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .float64_extract_high_word32(ConstOrV::from_v(input_f64)),
                            );
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_goto_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(high_word.value()),
                                            <ConstOrV<Word32, u32>>::new(HOLE_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    Ptr::to(
                                        &mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .heap_constant::<Undefined, Handle_2<Undefined>>(
                                                self.factory.undefined_value(),
                                            ),
                                        ),
                                    ),
                                );
                        }
                        if need_undefined_check {
                            if !high_word.has_value() {
                                high_word = OptionalV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .float64_extract_high_word32(ConstOrV::from_v(input_f64)),
                                );
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_goto_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(high_word.value()),
                                            <ConstOrV<Word32, u32>>::new(UNDEFINED_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    Ptr::to(
                                        &mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .heap_constant::<Undefined, Handle_2<Undefined>>(
                                                self.factory.undefined_value(),
                                            ),
                                        ),
                                    ),
                                );
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_goto(
                        done,
                        Ptr::to(&mut TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, HeapNumber>(
                            self.allocate_heap_number::<AssemblerBytecodeHandlerReducer, List1_2>(input_f64),
                        )),
                    );
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_heap_number_union(result)
            }
            // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
            // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => V::<JSPrimitive>::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .tag_smi(ConstOrV::from_v(V::<Word32>::cast(input))),
            ),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
                rt::object!(
                    done = Label::<LabelBase<false, Boolean>>::construct_graph_emitter_machine_lowering_reducer(
                        self.p(),
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(V::cast(input), BranchHint::None),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_goto(
                                done,
                                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, True>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .heap_constant::<True, Handle_2<True>>(self.factory.true_value()),
                                )),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_goto(
                                done,
                                Ptr::to(&mut TupleV::<V<Boolean>>::from_value_2::<_, False>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .heap_constant::<False, Handle_2<False>>(self.factory.false_value()),
                                )),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v_boolean(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                let input_w32 = V::<Word32>::cast(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => V::<JSPrimitive>::from_v_string(
                        self.string_from_single_char_code::<AssemblerBytecodeHandlerReducer, List1_2>(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .word32_bitwise_and(ConstOrV::from_v(input_w32), <ConstOrV<Word32, u32>>::new(0xFFFF)),
                        ),
                    ),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => V::<JSPrimitive>::from_v_string(
                        self.string_from_single_code_point::<AssemblerBytecodeHandlerReducer, List1_2>(
                            input_w32,
                            UnicodeEncoding::UTF32,
                        ),
                    ),
                    _ => unreachable!(),
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        &self,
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
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .float64_constant_f64(4503599627370496.0E0);
                    let minus_two_52 =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .float64_constant_f64(-4503599627370496.0E0);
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
                            done = Label::<LabelBase<false, Float64>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(temp1), ConstOrV::from_v(input_f64)), BranchHint::None), done, temp1, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_equal(
                                                <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                <ConstOrV<Float64, f64>>::new(0.0),
                                            ),
                                            BranchHint::False,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_bind_if(
                                                ConditionWithHint::new(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                                    )
                                                    .float64_less_than_or_equal(
                                                        <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                        <ConstOrV<Float64, f64>>::from_v(minus_two_52),
                                                    ),
                                                    BranchHint::False,
                                                ),
                                                state.p(),
                                            ) {
                                                goto!(self, done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_bind_else(state.p())
                                            {
                                                let temp1 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .float64_sub(
                                                    <ConstOrV<Float64, f64>>::new(-0.0),
                                                    ConstOrV::from_v(input_f64),
                                                );
                                                let temp2 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .float64_sub(
                                                    ConstOrV::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                                        )
                                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                                    ),
                                                    ConstOrV::from_v(two_52),
                                                );
                                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(temp1), ConstOrV::from_v(temp2)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp2), <ConstOrV<Float64, f64>>::new(1.0)))), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_end_if(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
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
                            done = Label::<LabelBase<false, Float64>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(input_f64), ConstOrV::from_v(temp1)), BranchHint::None), done, temp1, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_equal(
                                                <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                <ConstOrV<Float64, f64>>::new(0.0),
                                            ),
                                            BranchHint::False,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_bind_if(
                                                ConditionWithHint::new(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                                    )
                                                    .float64_less_than_or_equal(
                                                        <ConstOrV<Float64, f64>>::from_v(input_f64),
                                                        <ConstOrV<Float64, f64>>::from_v(minus_two_52),
                                                    ),
                                                    BranchHint::False,
                                                ),
                                                state.p(),
                                            ) {
                                                goto!(self, done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            if rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_bind_else(state.p())
                                            {
                                                let temp1 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .float64_sub(
                                                    <ConstOrV<Float64, f64>>::new(-0.0),
                                                    ConstOrV::from_v(input_f64),
                                                );
                                                let temp2 = rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .float64_sub(
                                                    ConstOrV::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                                        )
                                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                                    ),
                                                    ConstOrV::from_v(two_52),
                                                );
                                                goto_if_not_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(temp2), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-1.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                                )
                                                .control_flow_helper_finish_if_block(state.p());
                                            }
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .control_flow_helper_end_if(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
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
                            done = Label::<LabelBase<false, Float64>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        let value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .float64_round_down(ConstOrV::from_v(input_f64));
                        let temp1 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .float64_sub(ConstOrV::from_v(input_f64), ConstOrV::from_v(value));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(temp1), <ConstOrV<Float64, f64>>::new(0.5)), BranchHint::None), done, value, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(<ConstOrV<Float64, f64>>::new(0.5), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(value), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                        let temp2 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .float64_mod(ConstOrV::from_v(value), <ConstOrV<Float64, f64>>::new(2.0));
                        goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_equal(ConstOrV::from_v(temp2), <ConstOrV<Float64, f64>>::new(0.0)), BranchHint::None), done, value, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_add(<ConstOrV<Float64, f64>>::from_v(value), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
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
                            done = Label::<LabelBase<false, Float64>>::construct_graph_emitter_machine_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_less_than(
                                            <ConstOrV<Float64, f64>>::new(0.0),
                                            <ConstOrV<Float64, f64>>::from_v(input_f64),
                                        ),
                                        BranchHint::None,
                                    ),
                                    state.p(),
                                )
                            {
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(two_52), <ConstOrV<Float64, f64>>::from_v(input_f64)), BranchHint::False), done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                let temp1 = rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBytecodeHandlerReducer
                                )
                                .float64_sub(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(input_f64)),
                                    ),
                                    ConstOrV::from_v(two_52),
                                );
                                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than(ConstOrV::from_v(input_f64), ConstOrV::from_v(temp1)), BranchHint::None), done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp1), <ConstOrV<Float64, f64>>::new(1.0)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                goto!(self, done, temp1, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_equal(<ConstOrV<Float64, f64>>::from_v(input_f64), <ConstOrV<Float64, f64>>::new(0.0)), BranchHint::False), done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                    goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_less_than_or_equal(<ConstOrV<Float64, f64>>::from_v(input_f64), <ConstOrV<Float64, f64>>::from_v(minus_two_52)), BranchHint::False), done, input_f64, AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                    let temp1 = rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), ConstOrV::from_v(input_f64));
                                    let temp2 = rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .float64_sub(
                                        ConstOrV::from_v(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_add(ConstOrV::from_v(two_52), ConstOrV::from_v(temp1)),
                                        ),
                                        ConstOrV::from_v(two_52),
                                    );
                                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceBytecodeHandlerReducer
                                            )
                                            .float64_less_than(
                                                <ConstOrV<Float64, f64>>::from_v(temp1),
                                                <ConstOrV<Float64, f64>>::from_v(temp2),
                                            ),
                                            BranchHint::None,
                                        ),
                                        state.p(),
                                    ) {
                                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::from_v(temp2), <ConstOrV<Float64, f64>>::new(1.0)))), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).float64_sub(<ConstOrV<Float64, f64>>::new(-0.0), <ConstOrV<Float64, f64>>::from_v(temp2)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Float64, f64>);
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceBytecodeHandlerReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBytecodeHandlerReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        let result =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                                .parts()
                                .1;
                        return V::from_v_float64(result);
                    }
                    unreachable!();
                }
                // DCHECK(FloatUnaryOp::is_supported(kind, rep));
                _ => {}
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBytecodeHandlerReducer>::reduce_float_unary_float(
            self, input, kind, rep,
        ))
    }

    /// Pass {bitfield} = {digit} = OpIndex::invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn allocate_bigint(&self, bitfield: V<Word32>, digit: V<Word64>) -> V<BigInt> {
        if self.asm().generating_unreachable_operations() {
            return V::invalid();
        }
        // DCHECK(Is64());
        // DCHECK_EQ(bitfield.valid(), digit.valid());
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .heap_constant(self.factory.bigint_map());
        let mut bigint = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .allocate::<FreshlyAllocatedBigInt>(
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .int_ptr_constant(BigInt::size_for(if digit.valid() { 1i32 } else { 0i32 } as u32) as isize),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .initialize_field_field_access(
                bigint.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(map),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .initialize_field_field_access(
                bigint.p(),
                Ptr::to(&mut AccessBuilder::for_bigint_bitfield()),
                V::from_v_word32_word_with_bits(if bitfield.valid() {
                    bitfield
                } else {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .word32_constant(ZERO_BITFIELD)
                }),
            );
        if digit.valid() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .initialize_field_field_access(
                    bigint.p(),
                    Ptr::to(&mut AccessBuilder::for_bigint_least_significant_digit64()),
                    V::from_v_word64_word_with_bits(digit),
                );
        }
        V::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .finish_initialization(bigint.p()),
        )
    }
}
