// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/define-assembler-macros.inc

macro_rules! goto {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
            >,
        >::control_flow_helper_goto::<
            crate::src::compiler::turboshaft::assembler::Label<
                crate::src::compiler::turboshaft::index::WordWithBits<32>,
            >,
            *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::lib::tuple::TupleWord32,
            crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop,
        >(
            &raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<
                crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer,
            >::asm($this))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
                    >,
                >,
            $label,
            &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u::<
                crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::WordWithBits<32>>,
                crate::src::compiler::turboshaft::index::WordWithBits<32>,
            >($a),
        )
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer,
            >,
        >::control_flow_helper_goto::<
            crate::src::compiler::turboshaft::assembler::Label_2,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::src::compiler::turboshaft::assembler::LabelBase_2<false>,
        >(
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
            $label,
            rt::zeroed!(crate::lib::tuple::tuple_5),
        )
    };
}
pub(crate) use goto;

macro_rules! goto_2 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::WordWithBits<32>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::lib::tuple::TupleWord32, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u::<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::WordWithBits<32>>, crate::src::compiler::turboshaft::index::WordWithBits<32>>($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
}
pub(crate) use goto_2;

macro_rules! goto_3 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer>>::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::WordWithBits<32>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::lib::tuple::TupleWord32, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop>(&raw mut (*crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer>>, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u::<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::WordWithBits<32>>, crate::src::compiler::turboshaft::index::WordWithBits<32>>($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
}
pub(crate) use goto_3;

macro_rules! goto_4 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer,
            >,
        >::control_flow_helper_goto::<
            crate::src::compiler::turboshaft::assembler::Label<
                crate::src::compiler::turboshaft::index::WordWithBits<64>,
            >,
            *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord64>,
            crate::lib::tuple::TupleWord64,
            crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord64>,
            crate::src::compiler::turboshaft::assembler::LabelBaseWord64NoLoop,
        >(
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
            $label,
            &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord64>::from_u::<
                crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::WordWithBits<64>>,
                crate::src::compiler::turboshaft::index::WordWithBits<64>,
            >($a),
        )
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterTurbolevEarlyLoweringReducer,
            >,
        >::control_flow_helper_goto::<
            crate::src::compiler::turboshaft::assembler::Label_2,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::src::compiler::turboshaft::assembler::LabelBase_2<false>,
        >(
            &raw mut (*crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor::asm($this))
                .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterTurbolevEarlyLoweringReducer,
                    >,
                >,
            $label,
            rt::zeroed!(crate::lib::tuple::tuple_5),
        )
    };
}
pub(crate) use goto_4;

#[cfg(feature = "unittests")]
macro_rules! goto_if {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
            >,
        >::control_flow_helper_goto_if::<
            crate::src::compiler::turboshaft::assembler::Label<
                crate::src::compiler::turboshaft::index::WordWithBits<32>,
            >,
            *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::lib::tuple::TupleWord32,
            crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop,
        >(
            &raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<
                crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer,
            >::asm($this))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
                    >,
                >,
            $cond,
            $label,
            &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u_i32($a),
        )
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
            >,
        >::control_flow_helper_goto_if::<
            crate::src::compiler::turboshaft::assembler::Label_2,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::src::compiler::turboshaft::assembler::LabelBase_2<false>,
        >(
            &raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<
                crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer,
            >::asm($this))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
                    >,
                >,
            $cond,
            $label,
            rt::zeroed!(crate::lib::tuple::tuple_5),
        )
    };
}
#[cfg(feature = "unittests")]
pub(crate) use goto_if;

macro_rules! goto_if_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::WordWithBits<32>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::lib::tuple::TupleWord32, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $cond, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
}
pub(crate) use goto_if_2;

macro_rules! goto_if_3 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
            >,
        >::control_flow_helper_goto_if::<
            crate::src::compiler::turboshaft::assembler::Label<
                crate::src::compiler::turboshaft::index::FloatWithBits<64>,
            >,
            *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>,
            crate::lib::tuple::TupleFloat64,
            crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>,
            crate::src::compiler::turboshaft::assembler::LabelBaseFloat64,
        >(
            &raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<
                crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer,
            >::asm($this))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
                    >,
                >,
            $cond,
            $label,
            &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVFloat64>::from_u::<
                crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::FloatWithBits<64>>,
                crate::src::compiler::turboshaft::index::FloatWithBits<64>,
            >($a),
        )
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerVariableReducer,
            >,
        >::control_flow_helper_goto_if::<
            crate::src::compiler::turboshaft::assembler::Label_2,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::src::compiler::turboshaft::assembler::LabelBase_2<false>,
        >(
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
            $cond,
            $label,
            rt::zeroed!(crate::lib::tuple::tuple_5),
        )
    };
}
pub(crate) use goto_if_3;

macro_rules! goto_if_4 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::FloatWithBits<64>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>, crate::lib::tuple::TupleFloat64, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>, crate::src::compiler::turboshaft::assembler::LabelBaseFloat64>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $cond, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVFloat64>::from_u::<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::FloatWithBits<64>>, crate::src::compiler::turboshaft::index::FloatWithBits<64>>($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer::<crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer<crate::src::compiler::turboshaft::assembler::EmitProjectionReducerWasmLoweringReducer>>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerMachineOptimizationReducer>>, $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
}
pub(crate) use goto_if_4;

macro_rules! goto_if_not {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
            >,
        >::control_flow_helper_goto_if_not::<
            crate::src::compiler::turboshaft::assembler::Label<
                crate::src::compiler::turboshaft::index::WordWithBits<32>,
            >,
            *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::lib::tuple::TupleWord32,
            crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>,
            crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop,
        >(
            &raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<
                crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer,
            >::asm($this))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer,
                    >,
                >,
            $cond,
            $label,
            &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u_i32($a),
        )
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<
            crate::src::compiler::turboshaft::assembler::ReducerBase<
                crate::src::compiler::turboshaft::assembler::GraphEmitterWasmInJSInliningReducer,
            >,
        >::control_flow_helper_goto_if_not::<
            crate::src::compiler::turboshaft::assembler::Label_2,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::lib::tuple::tuple_5,
            crate::src::compiler::turboshaft::assembler::LabelBase_2<false>,
        >(
            &raw mut (*crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<
                crate::src::compiler::turboshaft::assembler::AssemblerWasmInJSInliningReducer,
            >::asm(
                $this
                    as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<
                        crate::src::compiler::turboshaft::assembler::AssemblerWasmInJSInliningReducer,
                    >,
            ))
            .base_reducer_stack
                as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<
                    crate::src::compiler::turboshaft::assembler::ReducerBase<
                        crate::src::compiler::turboshaft::assembler::GraphEmitterWasmInJSInliningReducer,
                    >,
                >,
            $cond,
            $label,
            rt::zeroed!(crate::lib::tuple::tuple_5),
        )
    };
}
pub(crate) use goto_if_not;

macro_rules! goto_if_not_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::WordWithBits<32>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::lib::tuple::TupleWord32, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $cond, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer::<crate::src::compiler::turboshaft::variable_reducer::VariableReducer<crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
}
pub(crate) use goto_if_not_2;

macro_rules! goto_if_not_3 {
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer::<crate::src::compiler::turboshaft::variable_reducer::VariableReducer<crate::src::compiler::turboshaft::assembler::EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::FloatWithBits<64>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>, crate::lib::tuple::TupleFloat64, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVFloat64>, crate::src::compiler::turboshaft::assembler::LabelBaseFloat64>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>, $cond, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVFloat64>::from_u::<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::FloatWithBits<64>>, crate::src::compiler::turboshaft::index::FloatWithBits<64>>($a))
    };
}
pub(crate) use goto_if_not_3;

macro_rules! goto_if_not_4 {
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label_2, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::lib::tuple::tuple_5, crate::src::compiler::turboshaft::assembler::LabelBase_2<false>>(&raw mut (*crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_5))
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::Label<crate::src::compiler::turboshaft::index::WordWithBits<32>>, *const crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::lib::tuple::TupleWord32, crate::lib::tuple::tuple<crate::src::compiler::turboshaft::index::ConstOrVWord32>, crate::src::compiler::turboshaft::assembler::LabelBaseWord32NoLoop>(&raw mut (*crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducerMachineLoweringReducer>::asm($this)).base_reducer_stack as *mut crate::src::compiler::turboshaft::assembler::AssemblerOpInterface<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitterMachineLoweringReducer>>, $cond, $label, &crate::lib::tuple::tuple::<crate::src::compiler::turboshaft::index::ConstOrVWord32>::from_u::<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::WordWithBits<32>>, crate::src::compiler::turboshaft::index::WordWithBits<32>>($a))
    };
}
pub(crate) use goto_if_not_4;
