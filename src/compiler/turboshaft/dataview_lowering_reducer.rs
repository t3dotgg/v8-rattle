// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dataview-lowering-reducer.h

use crate::src::base::logging::unreachable;
use crate::src::base::template_meta_programming::list::{List1MachineLoweringReducer, List1ReducerBase};
use crate::src::common::globals::{
    BranchHint, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY,
    EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY,
    EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint,
    ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer,
    GeneratingUnreachableOperations, GraphEmitter, ReduceIfReachableChange, ReduceIfReachableWordUnary, ReducerBase,
    Resolve, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, Float32, Float64, OpIndex, OptionalOpIndex, V, Word32, Word64};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, register_representation_for_array_type};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, MemoryRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceConstantContinuation, ReduceOperationWith2Args};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::ReduceIfReachableShift;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer<Next> {
    pub base: Next,
}

impl<Next: Copy> DataViewLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<T, U, U, V, (), (), (), (), (), ()>,
    {
        <Next as Construct<T, U, U, V, (), (), (), (), (), ()>>::construct(this as *mut Next);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn build_reverse_bytes<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        type_: ExternalArrayType,
        value: OpIndex,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word32, index::V<Word32>>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordUnary<32, index::V<Word32>, (), (), (), (), (), ()>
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
            EXTERNAL_INT16_ARRAY => return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value))), ConstOrV::<Word32, u32>::new(16)).base,
            EXTERNAL_FLOAT16_ARRAY | EXTERNAL_UINT16_ARRAY => return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value))), ConstOrV::<Word32, u32>::new(16)).base,
            EXTERNAL_INT32_ARRAY | EXTERNAL_UINT32_ARRAY => return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_op_index(value)).base,
            EXTERNAL_FLOAT32_ARRAY => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_float32_to_word32::<V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Float32, f32>::from_op_index(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_reverse_bytes::<(), (), V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::bitcast_word32_to_float32::<V, EmitProjectionReducer<V>, W, X>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(reversed)).base;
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Construct<T, U, V, (), (), (), (), (), (), ()>
    for DataViewLoweringReducer<Next>
where
    Next: Construct<T, U, U, V, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DataViewLoweringReducer::<Next>::construct::<T, U, V>(this) }
}

impl<Next: Copy> Destroy for DataViewLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DataViewLoweringReducer::<Next>::destroy(this) }
}

impl
    DataViewLoweringReducer<
        MachineLoweringReducer<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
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
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)),
            memory_rep,
            0,
            0,
        );
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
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
                        result,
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
                        result,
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
        VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            result,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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

impl
    DataViewLoweringReducer<
        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::load_optional_op_index_u8::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)),
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)),
            memory_rep,
            0,
            0,
        );
        let result = VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::new_loop_invariant_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), register_representation_for_array_type(element_type).base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        ConditionWithHint::new(is_little_endian, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), result, value);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), result, Self::build_reverse_bytes::<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(this, element_type, value));
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::retain::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)),
            object,
        );
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::get_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), result)
    }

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
        let value_to_store = VariableReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
        >::new_loop_invariant_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)),
            register_representation_for_array_type(element_type).base,
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        ConditionWithHint::new(is_little_endian, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), value_to_store, value);
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::set_variable::<AssemblerDataViewLoweringReducerVariableReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), value_to_store, Self::build_reverse_bytes::<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>(this, element_type, value));
                }
                if bound != 0 {
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerVariableReducer,
                        >(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::store_optional_op_index_op_index::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), storage.base, OptionalOpIndex::from_op_index(index.base), VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::get_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)), value_to_store), LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)), memory_rep, WriteBarrierKind::NoWriteBarrier, 0, 0, false, TRUSTED_POINTER_NULL_TAG);
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::retain::<
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)),
            object,
        );
        OpIndex::new()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/dataview_lowering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
