// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dataview-lowering-reducer.h

use crate::src::base::logging::unreachable;
use crate::src::common::globals::{
    BranchHint, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY,
    EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY,
    EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterface,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Construct, ControlFlowHelperIfState,
    Destroy, EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, GraphEmitterDataViewLoweringReducerVariableReducer,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{
    ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, OpIndex, OptionalOpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, register_representation_for_array_type};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer<Next> {
    pub base: Next,
}

pub type DataViewLoweringReducerStackBottom = DataViewLoweringReducer<
    FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>,
>;

impl<Next: Copy> DataViewLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy>(this: *mut Self)
    where
        Next: Construct<T, U, (), (), (), ()>,
    {
        <Next as Construct<T, U, (), (), (), ()>>::construct(this as *mut Next);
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
}

impl<Next: Copy, T: Copy, U: Copy> Construct<T, U, (), (), (), ()> for DataViewLoweringReducer<Next>
where
    Next: Construct<T, U, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DataViewLoweringReducer::<Next>::construct::<T, U>(this) }
}

impl<Next: Copy> Destroy for DataViewLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DataViewLoweringReducer::<Next>::destroy(this) }
}

impl DataViewLoweringReducer<MachineLoweringReducerAssemblerOpInterface> {
    #[inline]
    pub unsafe fn build_reverse_bytes(this: *mut Self, type_: ExternalArrayType, value: OpIndex) -> OpIndex {
        match type_ {
            EXTERNAL_INT8_ARRAY | EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY => return value,
            EXTERNAL_INT16_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_shift_right_arithmetic(
                &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                    .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_op_index(value),
                )),
                ConstOrVWord32::new(16),
            )
            .base,
            EXTERNAL_FLOAT16_ARRAY | EXTERNAL_UINT16_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_shift_right_logical(
                &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                    .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_op_index(value),
                )),
                ConstOrVWord32::new(16),
            )
            .base,
            EXTERNAL_INT32_ARRAY | EXTERNAL_UINT32_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word32_reverse_bytes(
                &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                    .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord32::from_op_index(value),
            )
            .base,
            EXTERNAL_FLOAT32_ARRAY => {
                let bytes = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::bitcast_float32_to_word32(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVFloat32::from_op_index(value),
                );
                let reversed = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word32_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord32::from_v(bytes),
                );
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::bitcast_word32_to_float32(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(reversed)).base;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                let bytes = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::bitcast_float64_to_word64(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVFloat64::from_op_index(value),
                );
                let reversed = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                >::word64_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    ConstOrVWord64::from_v(bytes),
                );
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::bitcast_word64_to_float64(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(reversed)).base;
            }
            EXTERNAL_BIGINT64_ARRAY | EXTERNAL_BIG_UINT64_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::word64_reverse_bytes(
                &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                    .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                ConstOrVWord64::from_op_index(value),
            )
            .base,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_optional_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, storage.base, OptionalOpIndex::from_op_index(index.base), LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)), memory_rep, 0, 0);
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(
            &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack
                as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            register_representation_for_array_type(element_type).base,
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_if(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        ConditionWithHint::new(is_little_endian, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                        result,
                        value,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_else(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                        result,
                        Self::build_reverse_bytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::retain(
            &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            object,
        );
        VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
            &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack
                as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        value: OpIndex,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let value_to_store =
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(
                &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                    .base_reducer_stack
                    as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                register_representation_for_array_type(element_type).base,
            );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_end_if_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_if(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        ConditionWithHint::new(is_little_endian, BranchHint::None),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                        value_to_store,
                        value,
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >::control_flow_helper_bind_else(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                            >,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
                        value_to_store,
                        Self::build_reverse_bytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_finish_if_block_wasm_lowering_reducer(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_optional_op_index(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, storage.base, OptionalOpIndex::from_op_index(index.base), VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(&raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, value_to_store), LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)), memory_rep, WriteBarrierKind::NoWriteBarrier, 0, 0, false, TRUSTED_POINTER_NULL_TAG);
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::retain(
            &raw mut (*Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>,
            object,
        );
        OpIndex::new()
    }
}

impl DataViewLoweringReducer<VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>> {
    #[inline]
    pub unsafe fn build_reverse_bytes(this: *mut Self, type_: ExternalArrayType, value: OpIndex) -> OpIndex {
        match type_ {
            EXTERNAL_INT8_ARRAY | EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY => return value,
            EXTERNAL_INT16_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
            >::word32_shift_right_arithmetic(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
                >::word32_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                    ConstOrVWord32::from_op_index(value),
                )),
                ConstOrVWord32::new(16),
            )
            .base,
            EXTERNAL_FLOAT16_ARRAY | EXTERNAL_UINT16_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
            >::word32_shift_right_logical(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
                >::word32_reverse_bytes(
                    &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                    ConstOrVWord32::from_op_index(value),
                )),
                ConstOrVWord32::new(16),
            )
            .base,
            EXTERNAL_INT32_ARRAY | EXTERNAL_UINT32_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
            >::word32_reverse_bytes(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                ConstOrVWord32::from_op_index(value),
            )
            .base,
            EXTERNAL_FLOAT32_ARRAY => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::bitcast_float32_to_word32(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVFloat32::from_op_index(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::word32_reverse_bytes(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVWord32::from_v(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::bitcast_word32_to_float32(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVWord32::from_v(reversed)).base;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                let bytes = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::bitcast_float64_to_word64(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVFloat64::from_op_index(value));
                let reversed = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::word64_reverse_bytes(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVWord64::from_v(bytes));
                return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::bitcast_word64_to_float64(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConstOrVWord64::from_v(reversed)).base;
            }
            EXTERNAL_BIGINT64_ARRAY | EXTERNAL_BIG_UINT64_ARRAY => return AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>,
            >::word64_reverse_bytes(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
                ConstOrVWord64::from_op_index(value),
            )
            .base,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::load_optional_op_index(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, storage.base, OptionalOpIndex::from_op_index(index.base), LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)), memory_rep, 0, 0);
        let result =
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::new_loop_invariant_variable(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                register_representation_for_array_type(element_type).base,
            );
        {
            let mut state =
                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConditionWithHint::new(is_little_endian, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                        result,
                        value,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                        result,
                        Self::build_reverse_bytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::retain(
            &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
            object,
        );
        VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::get_variable(
            &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
            result,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element(
        this: *mut Self,
        object: V<Object>,
        storage: V<WordWithBits<64>>,
        index: V<WordWithBits<64>>,
        value: OpIndex,
        is_little_endian: V<WordWithBits<32>>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let value_to_store =
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::new_loop_invariant_variable(
                &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                register_representation_for_array_type(element_type).base,
            );
        {
            let mut state =
                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, ConditionWithHint::new(is_little_endian, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                        value_to_store,
                        value,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::set_variable::<
                        AssemblerDataViewLoweringReducerVariableReducer,
                    >(
                        &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this))
                            .base_reducer_stack
                            as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
                        value_to_store,
                        Self::build_reverse_bytes(this, element_type, value),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::store_optional_op_index(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>, storage.base, OptionalOpIndex::from_op_index(index.base), VariableReducer::<EmitProjectionReducerDataViewLoweringReducerVariableReducer>::get_variable(&raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerVariableReducer>, value_to_store), LoadOpKind::not_load_eliminable(&mut LoadOpKind::maybe_unaligned(memory_rep)), memory_rep, WriteBarrierKind::NoWriteBarrier, 0, 0, false, TRUSTED_POINTER_NULL_TAG);
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>::retain(
            &raw mut (*Self::asm::<AssemblerDataViewLoweringReducerVariableReducer>(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerVariableReducer>>,
            object,
        );
        OpIndex::new()
    }
}
