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
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint,
    ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, EmitProjectionReducer, GraphEmitter,
    ReduceIfReachableChange, ReduceIfReachableConstant, ReduceIfReachableShift, ReduceIfReachableWordUnary,
    ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, Float32, Float64, OpIndex, OptionalOpIndex, V, Word32, Word64};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, register_representation_for_array_type};
use crate::src::compiler::turboshaft::representations::{FloatRepresentation, MemoryRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::select_lowering_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewLoweringReducer<Next> {
    pub base: Next,
}

rt::derives!([Next: Copy] DataViewLoweringReducer<Next>, base: Next);

impl
    DataViewLoweringReducer<
        FastApiCallLoweringReducer<
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiCallLoweringReducer::<
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        FastApiCallLoweringReducer::<
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >,
        >::destroy(self);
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
    pub unsafe fn construct(&self) {
        MachineLoweringReducer::<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineLoweringReducer::<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        &self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_optional_op_index(
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            Ptr::to(&mut LoadOpKind::maybe_unaligned(memory_rep)).not_load_eliminable(),
            memory_rep,
            0,
            0,
        );
        let result = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
        )
        .new_loop_invariant_variable(register_representation_for_array_type(element_type).base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(is_little_endian, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
                )
                .set_variable(result, value);
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>).set_variable(result, self.build_reverse_bytes::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(element_type, value));
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .retain(object);
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
        )
        .get_variable(result)
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element(
        &self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        value: OpIndex,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let value_to_store = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
        )
        .new_loop_invariant_variable(register_representation_for_array_type(element_type).base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(is_little_endian, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
                )
                .set_variable(value_to_store, value);
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>).set_variable(value_to_store, self.build_reverse_bytes::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(element_type, value));
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .store_optional_op_index(
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
            )
            .get_variable(value_to_store),
            Ptr::to(&mut LoadOpKind::maybe_unaligned(memory_rep)).not_load_eliminable(),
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
        rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .retain(object);
        OpIndex::new()
    }
}

impl
    DataViewLoweringReducer<
        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::construct_assembler(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::destroy(
            self,
        );
    }

    #[inline]
    pub unsafe fn reduce_load_data_view_element(
        &self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        let value = rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
        )
        .load_optional_op_index(
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            Ptr::to(&mut LoadOpKind::maybe_unaligned(memory_rep)).not_load_eliminable(),
            memory_rep,
            0,
            0,
        );
        let result = rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
        )
        .new_loop_invariant_variable(register_representation_for_array_type(element_type).base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(is_little_endian, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(result, value);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(
                    result,
                    self.build_reverse_bytes::<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase>(
                        element_type,
                        value,
                    ),
                );
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
        )
        .retain(object);
        rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
        )
        .get_variable(result)
    }

    #[inline]
    pub unsafe fn reduce_store_data_view_element(
        &self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        value: OpIndex,
        is_little_endian: V<Word32>,
        element_type: ExternalArrayType,
    ) -> OpIndex {
        let machine_type = AccessBuilder::for_typed_array_element(element_type, true).machine_type;
        let value_to_store = rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
        )
        .new_loop_invariant_variable(register_representation_for_array_type(element_type).base);
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_if(ConditionWithHint::new(is_little_endian, BranchHint::None), state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(value_to_store, value);
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
                )
                .set_variable_assembler(
                    value_to_store,
                    self.build_reverse_bytes::<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase>(
                        element_type,
                        value,
                    ),
                );
                rt::base_after!(
                    self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        let memory_rep = MemoryRepresentation::from_machine_type(machine_type);
        rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
        )
        .store_optional_op_index(
            storage.base,
            OptionalOpIndex::from_op_index(index.base),
            rt::base_after!(
                self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
                AssemblerData,
                VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>
            )
            .get_variable(value_to_store),
            Ptr::to(&mut LoadOpKind::maybe_unaligned(memory_rep)).not_load_eliminable(),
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
        rt::base_after!(
            self.asm::<AssemblerDataViewLoweringReducerVariableReducer>(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer
        )
        .retain(object);
        OpIndex::new()
    }
}

rt::forward!(DataViewLoweringReducer<FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>>> as Construct: construct(&self) = Self::construct);
rt::forward!(DataViewLoweringReducer<FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>>> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(DataViewLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>> as Construct: construct(&self) = Self::construct);
rt::forward!(DataViewLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>> as Destroy: destroy(&self) = Self::destroy);

impl<Next: Copy> DataViewLoweringReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn build_reverse_bytes<T: Copy, U: Copy>(&self, type_: ExternalArrayType, value: OpIndex) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word32, V<Word32>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordUnary<32, V<Word32>>
            + ReduceIfReachableChange<Float32, FloatRepresentation, WordRepresentation, V<Float32>>
            + ReduceIfReachableConstant<boxed_float::Float32>
            + ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, V<Word32>>
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, V<Float64>>
            + ReduceIfReachableConstant<boxed_float::Float64>
            + ReduceIfReachableWordUnary<64, V<Word64>>
            + ReduceIfReachableChange<Word64, WordRepresentation, FloatRepresentation, V<Word64>>,
    {
        match type_ {
            EXTERNAL_INT8_ARRAY | EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY => return value,
            EXTERNAL_INT16_ARRAY => {
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_shift_right_arithmetic(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word32_reverse_bytes(ConstOrV::from_op_index(value)),
                    ),
                    <ConstOrV<Word32, u32>>::new(16),
                )
                .base;
            }
            EXTERNAL_FLOAT16_ARRAY | EXTERNAL_UINT16_ARRAY => {
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_shift_right_logical(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word32_reverse_bytes(ConstOrV::from_op_index(value)),
                    ),
                    <ConstOrV<Word32, u32>>::new(16),
                )
                .base;
            }
            EXTERNAL_INT32_ARRAY | EXTERNAL_UINT32_ARRAY => {
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_reverse_bytes(ConstOrV::from_op_index(value))
                .base;
            }
            EXTERNAL_FLOAT32_ARRAY => {
                let bytes = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .bitcast_float32_to_word32(ConstOrV::from_op_index(value));
                let reversed = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_reverse_bytes(ConstOrV::from_v(bytes));
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .bitcast_word32_to_float32(ConstOrV::from_v(reversed))
                .base;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                let bytes = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .bitcast_float64_to_word64(ConstOrV::from_op_index(value));
                let reversed = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word64_reverse_bytes(ConstOrV::from_v(bytes));
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .bitcast_word64_to_float64(ConstOrV::from_v(reversed))
                .base;
            }
            EXTERNAL_BIGINT64_ARRAY | EXTERNAL_BIG_UINT64_ARRAY => {
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word64_reverse_bytes(ConstOrV::from_op_index(value))
                .base;
            }
            _ => {}
        }
        unreachable!()
    }
}
