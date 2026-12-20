// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dataview-lowering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/dataview_lowering_reducer.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;

impl<Next: Copy> DataViewLoweringReducer<Next> {
    #[inline]
    pub unsafe fn build_reverse_bytes<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        type_: ExternalArrayType,
        value: OpIndex,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ShiftRightArithmetic
            + ReduceIfReachableWordUnary<32, index::V<Word32>, (), (), (), (), (), ()>
            + Resolve<Word32, u32>
            + Word32ShiftRightLogical
            + ReduceIfReachableChange<Float32, FloatRepresentation, WordRepresentation, index::V<Float32>>
            + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, index::V<Word32>>
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
            + Resolve<Float64, f64>
            + ReduceIfReachableWordUnary<64, index::V<Word64>, (), (), (), (), (), ()>
            + ReduceIfReachableChange<Word64, WordRepresentation, FloatRepresentation, index::V<Word64>>,
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<V>, W, X>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, W, X>,
    {
        match type_ {
            EXTERNAL_INT8_ARRAY | EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY => return value,
            EXTERNAL_INT16_ARRAY => return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ShiftRightArithmetic>::word32_shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value))), ConstOrV::<Word32, u32>::new(16)).base,
            EXTERNAL_FLOAT16_ARRAY | EXTERNAL_UINT16_ARRAY => return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ShiftRightLogical>::word32_shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value))), ConstOrV::<Word32, u32>::new(16)).base,
            EXTERNAL_INT32_ARRAY | EXTERNAL_UINT32_ARRAY => return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value)).base,
            EXTERNAL_FLOAT32_ARRAY => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_float32_to_word32::<V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Float32, f32>::from_op_index(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_word32_to_float32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(reversed)).base;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_float64_to_word64(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Float64, f64>::from_op_index(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word64_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word64, usize>::from_v(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_word64_to_float64::<V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word64, usize>::from_v(reversed)).base;
            }
            EXTERNAL_BIGINT64_ARRAY | EXTERNAL_BIG_UINT64_ARRAY => return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word64_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word64, usize>::from_op_index(value)).base,
            _ => {}
        }
        unreachable!()
    }
}

impl
    DataViewLoweringReducer<
        MachineLoweringReducer<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_store_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        value: OpIndex,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let value_to_store =
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                register_representation_for_array_type(element_type).base,
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            ConditionWithHint::new(is_little_endian, BranchHint::None),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        value_to_store,
                        value,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        value_to_store,
                        Self::build_reverse_bytes::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_optional_op_index::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            (),
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                value_to_store,
            ),
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)),
            memory_rep,
            WriteBarrierKind::NoWriteBarrier,
            0,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::retain::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            object,
        );
        OpIndex::new()
    }
}

pub trait Word32ShiftRightArithmetic: Sized {
    unsafe fn word32_shift_right_arithmetic(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>;
}

pub trait Word32ShiftRightLogical: Sized {
    unsafe fn word32_shift_right_logical(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>;
}
