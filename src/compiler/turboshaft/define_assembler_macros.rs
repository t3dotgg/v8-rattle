// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/define-assembler-macros.inc

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1GraphEmitter>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::new($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>)), $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_2 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1MachineLoweringReducer>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::new($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor::asm($this)), $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_2;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_3 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1ReducerBase>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>)), $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::new($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_3;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_4 {
    ($this:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word64>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word64, usize>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word64>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word64, usize>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1ReducerBase>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>)), $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word64, usize>>::new($a))
    };
    ($this:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_4;

#[cfg(feature = "unittests")]
macro_rules! goto_if {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1GraphEmitter>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::from_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(feature = "unittests")]
pub(crate) use goto_if;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_if_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1MachineLoweringReducer>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::from_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_if_2;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_if_3 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Float64>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Float64>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1GraphEmitter>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>::new($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<crate::src::compiler::turboshaft::assembler::AssemblerDataViewLoweringReducerVariableReducer>)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_if_3;

#[cfg(not(feature = "libv8.so"))]
macro_rules! goto_if_4 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Float64>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Float64>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, (), (), (), (), crate::src::base::template_meta_programming::list::List1MachineLoweringReducer>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>::new($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), (), (), (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer::<crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer>::asm($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
#[cfg(not(feature = "libv8.so"))]
pub(crate) use goto_if_4;

macro_rules! goto_if_not {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), crate::src::base::template_meta_programming::list::List1GraphEmitter>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::from_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitter<crate::src::compiler::turboshaft::assembler::StackBottom<Assembler, crate::src::base::template_meta_programming::list::List1>>>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase::<Assembler>::asm($this as *mut crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase<Assembler>)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_if_not;

macro_rules! goto_if_not_2 {
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Word32>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Word32>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>, (), crate::src::base::template_meta_programming::list::List1MachineLoweringReducer>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Word32, u32>>::from_i32($a))
    };
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor::asm($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
}
pub(crate) use goto_if_not_2;

macro_rules! goto_if_not_3 {
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterface::<crate::src::compiler::turboshaft::assembler::ReducerBase<crate::src::compiler::turboshaft::assembler::GraphEmitter<crate::src::compiler::turboshaft::assembler::StackBottom<U, V>>>>::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(Self::asm::<U>($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Float64>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Float64>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, (), crate::src::base::template_meta_programming::list::List1GraphEmitter>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>::new($a))
    };
}
pub(crate) use goto_if_not_3;

macro_rules! goto_if_not_4 {
    ($this:expr, $cond:expr, $label:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase_2<false>, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, crate::lib::tuple::tuple_0, (), ()>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::assembler::EmitProjectionReducer<crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer>>::asm($this)), $cond, $label, rt::zeroed!(crate::lib::tuple::tuple_0))
    };
    ($this:expr, $cond:expr, $label:expr, $a:expr) => {
        crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<crate::src::compiler::turboshaft::assembler::LabelBase<false, crate::src::compiler::turboshaft::index::Float64>, *const crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, crate::lib::tuple::TupleV<crate::src::compiler::turboshaft::index::V<crate::src::compiler::turboshaft::index::Float64>>, crate::lib::tuple::TupleConstOrV<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>, (), crate::src::base::template_meta_programming::list::List1MachineLoweringReducer>(rt::base_after::<crate::src::compiler::turboshaft::assembler::AssemblerData, _, _>(crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer::<crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer<crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm($this)), $cond, $label, &crate::lib::tuple::TupleConstOrV::<crate::src::compiler::turboshaft::index::ConstOrV<crate::src::compiler::turboshaft::index::Float64, f64>>::new($a))
    };
}
pub(crate) use goto_if_not_4;

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/define_assembler_macros.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
