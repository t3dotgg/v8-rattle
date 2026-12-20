// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-js-lowering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_js_lowering_reducer.rs, or alone.

use super::*;

impl WasmJSLoweringReducer {
    #[inline]
    pub unsafe fn create_frame_state_for_stack_trace(
        this: *mut Self,
        frame_state: V<EagerFrameState>,
    ) -> V<LazyFrameState> {
        // TODO(dmercadier, dlehmann): Since this frame state is only used for stack
        // trace capturing and unwinding (as execution never resumes here), we could
        // optimize this to construct a simpler frame state (e.g., with empty/dead
        // locals) rather than copying all inputs from the original frame state.
        // Create new FrameState with the correct source position (the position of
        // the trap location).
        let frame_state_op = Operation::cast_mut::<FrameStateOp>(Graph::get_mut(
            AssemblerMaglevAssertTypesReducer::output_graph(Self::asm(this)),
            frame_state.base,
        )) as *const FrameStateOp;
        let data = (*frame_state_op).data;
        let info = (*data).frame_state_info;
        let origin = AssemblerMaglevAssertTypesReducer::current_operation_origin(Self::asm(this));
        let offset = (*GrowingOpIndexSidetable::<SourcePosition>::index(
            Graph::source_positions(AssemblerMaglevAssertTypesReducer::input_graph(Self::asm(this))),
            origin.base,
        ))
        .script_offset();
        let new_info = Zone::make::<FrameStateInfo>(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateInfo::new(
                BytecodeOffset::new(offset),
                FrameStateInfo::state_combine(info),
                FrameStateInfo::function_info(info),
            ),
        ) as *const FrameStateInfo;
        let new_data = Zone::make::<FrameStateData>(
            AssemblerMaglevAssertTypesReducer::graph_zone(Self::asm(this)),
            FrameStateData {
                frame_state_info: new_info,
                instructions: (*data).instructions,
                machine_types: (*data).machine_types,
                int_operands: (*data).int_operands,
            },
        );
        AssemblerOpInterfaceMaglevAssertTypesReducer::frame_state_2::<
            LazyFrameState,
            StackCheckLoweringReducer<StoreStoreEliminationReducer<Self>>,
            ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OperationT::<FrameStateOp>::inputs_2(frame_state_op as *const OperationT<FrameStateOp>),
            (*frame_state_op).inlined,
            new_data,
        )
    }
}
