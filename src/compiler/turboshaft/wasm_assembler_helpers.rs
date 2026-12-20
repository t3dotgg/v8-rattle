// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-assembler-helpers.h

macro_rules! load_immutable_protected_instance_field {
    ($this:expr, $instance:expr) => {
        crate::src::compiler::turboshaft::index::V::<crate::src::objects::fixed_array::TrustedFixedArray>::cast::<
            crate::src::objects::objects::Object,
        >(crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer,
            >,
        >::load_protected_pointer_field(
            &raw mut (*crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<
                crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer,
            >::asm(
                $this
                    as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<
                        crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer,
                    >,
            ))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer,
                    >,
                >,
            $instance,
            crate::src::compiler::turboshaft::operations::LoadOpKind::tagged_base().immutable(),
            crate::src::wasm::wasm_objects::WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32,
        ))
    };
}
pub(crate) use load_immutable_protected_instance_field;
