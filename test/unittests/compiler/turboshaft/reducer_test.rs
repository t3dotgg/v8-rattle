// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.cc, test/unittests/compiler/turboshaft/reducer-test.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder;
use crate::lib::algorithm::count_if;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrAssembler, UniquePtrOfstream, UniquePtrOptimizedCompilationInfo, UniquePtrPipelineData};
use crate::lib::set::SetOpIndexAllocator;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorOpIndex, __tree_node_2, ne_tree_const_iterator};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_map::{
    SmallMapCapturedOperation, SmallMapConstIteratorStringMapSmallMapDefaultInit, SmallMapIteratorString,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::number_builtins_reducer::Asm;
use crate::src::builtins::profile_data_reader::Construct;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerGraphVisitor, AssemblerOpInterface, EmitProjectionReducer,
    EmitProjectionReducerBranchEliminationReducerGraphVisitor, EmitProjectionReducerDeadCodeEliminationReducer,
    EmitProjectionReducerDuplicationOptimizationReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor, GraphEmitterVariableReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor,
    GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Graph, GraphOrigin, OpIndexIterator, OperationIterator};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{Opcode, Operation};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, indirect_handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft::{control_flow_unittest, duplication_optimization_reducer_unittest};
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure;
use crate::test_::unittests::copies::lib::memory::make_unique_0_assembler;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerVariableReducer, AssemblerWasmLoadEliminationReducer,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance {
    pub data: *mut PipelineData,
    pub assembler: UniquePtrAssembler,
    pub graph: *mut Graph,
    pub stream: UniquePtrOfstream,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub context: Handle<Context>,
    pub captured_operations: SmallMapCapturedOperation,
    pub parameters: SmallVector<OpIndex, 4>,
}

impl TestInstance {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<OpIndex, 4>>::destroy(&raw mut (*this).parameters);
        SmallMapCapturedOperation::destroy_string(&raw mut (*this).captured_operations);
        UniquePtrOfstream::destroy::<(), (), ()>(&raw mut (*this).stream);
        UniquePtrAssembler::destroy_2::<()>(&raw mut (*this).assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedOperation {
    pub instance: *mut TestInstance,
    pub input: OpIndex,
    pub generated_output: SetOpIndexAllocator,
}

impl CapturedOperation {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        SetOpIndexAllocator::empty(&raw const (*this).generated_output)
    }

    #[inline]
    pub unsafe fn is(this: *const Self, index: OpIndex) -> bool {
        SetOpIndexAllocator::size(&raw const (*this).generated_output) == 1
            && SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(
                &raw const (*this).generated_output,
                &raw const index,
            )
    }

    #[inline]
    pub unsafe fn get_first<Op: Copy, const N: u8>(this: *const Self) -> *const Op {
        let mut begin = SetOpIndexAllocator::begin_const_2(&raw const (*this).generated_output);
        let end = SetOpIndexAllocator::end_const_2(&raw const (*this).generated_output);
        while ne_tree_const_iterator::<OpIndex, __tree_node_2<OpIndex>>(begin, end) {
            let o = *TreeConstIteratorOpIndex::deref::<OpIndex>(&raw const begin);
            let result = Operation::try_cast_mut::<Op, N>(Graph::get_mut(TestInstance::graph((*this).instance), o));
            if !result.is_null() {
                return result;
            }
            TreeConstIteratorOpIndex::inc(&raw mut begin);
        }
        std::ptr::null::<Op>()
    }

    #[inline]
    pub unsafe fn get_as<Op: Copy, const N: u8>(this: *const Self) -> *const Op { Self::get_first::<Op, N>(this) }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const Operation {
        Graph::get_mut(
            TestInstance::graph((*this).instance),
            *TreeConstIteratorOpIndex::deref::<OpIndex>(&SetOpIndexAllocator::begin_const_2(
                &raw const (*this).generated_output,
            )),
        )
    }
}

impl rt::Destroy for CapturedOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedOperation) { CapturedOperation::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureHelper {
    pub instance: *mut TestInstance,
    pub key: basic_string<i8>,
}

impl CaptureHelper {
    #[inline]
    pub unsafe fn assign(this: *mut Self, value: OpIndex) -> OpIndex {
        TestInstance::capture((*this).instance, value, &raw const (*this).key)
    }
}

impl rt::Destroy for CaptureHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureHelper) { CaptureHelper::destroy(this) }
}

impl CapturedOperation {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).input = OpIndex::new();
        SetOpIndexAllocator::construct(&raw mut (*this).generated_output);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).instance = (*p1).instance;
        (*this).input = (*p1).input;
        SetOpIndexAllocator::construct_move(&raw mut (*this).generated_output, &raw mut (*p1).generated_output);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).instance = (*p1).instance;
        (*this).input = (*p1).input;
        SetOpIndexAllocator::assign_move_set_move::<__tree_node_2<OpIndex>>(
            &raw mut (*this).generated_output,
            &raw mut (*p1).generated_output,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetOpIndexAllocator::destroy_2(&raw mut (*this).generated_output); }
}

impl TestInstance {
    #[inline]
    pub unsafe fn create_from_graph<Builder: Copy>(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_count: i32,
        builder: *const Builder,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) where
        Builder: Call,
    {
        Self::construct(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = AssemblerVariableReducer::new_block(Self::asm(ret));
        AssemblerVariableReducer::bind(Self::asm(ret), start_block);
        for i in 0..parameter_count {
            <SmallVector<OpIndex, 4>>::push_back(
                &raw mut (*ret).parameters,
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::parameter_register_representation(
                    &raw mut (*Self::asm(ret)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    i,
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                ),
            );
        }
        <Builder as Call>::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::clear_assembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure<Builder: Copy>(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const Builder,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) where
        Builder: control_flow_unittest::Call,
    {
        Self::construct(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = AssemblerVariableReducer::new_block(Self::asm(ret));
        AssemblerVariableReducer::bind(Self::asm(ret), start_block);
        for i in 0..parameter_reps.size() {
            <SmallVector<OpIndex, 4>>::push_back(
                &raw mut (*ret).parameters,
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::parameter_register_representation(
                    &raw mut (*Self::asm(ret)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    i as i32,
                    *parameter_reps.index(i),
                    std::ptr::null::<i8>(),
                ),
            );
        }
        <Builder as control_flow_unittest::Call>::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::clear_assembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation<Builder: Copy>(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const Builder,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) where
        Builder: duplication_optimization_reducer_unittest::Call,
    {
        Self::construct(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = AssemblerVariableReducer::new_block(Self::asm(ret));
        AssemblerVariableReducer::bind(Self::asm(ret), start_block);
        for i in 0..parameter_reps.size() {
            <SmallVector<OpIndex, 4>>::push_back(
                &raw mut (*ret).parameters,
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::parameter_register_representation(
                    &raw mut (*Self::asm(ret)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    i as i32,
                    *parameter_reps.index(i),
                    std::ptr::null::<i8>(),
                ),
            );
        }
        <Builder as duplication_optimization_reducer_unittest::Call>::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::clear_assembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn get_parameter<T: Copy>(this: *mut Self, index: i32) -> V<T> {
        V::<T>::from_op_index(*<SmallVector<OpIndex, 4>>::index(&raw mut (*this).parameters, index as usize))
    }

    #[inline]
    pub unsafe fn capture_v<T: Copy>(this: *mut Self, input: V<T>, key: *const basic_string<i8>) -> V<T> {
        V::<T>::cast_op_index(Self::capture(this, input.base, key))
    }

    #[inline]
    pub unsafe fn get_captured_as<Op: Copy, const N: u8>(this: *const Self, key: *const basic_string<i8>) -> *const Op {
        CapturedOperation::get_as::<Op, N>(Self::get_capture(this, key))
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerVariableReducer { (*this).assembler.deref() }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { (*this).graph }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> V<Context> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant_no_hole::<Context>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            (*this).context,
        )
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut AssemblerVariableReducer { Self::asm(this) }

    #[inline]
    pub unsafe fn clear_assembler(this: *mut Self) {
        UniquePtrAssembler::reset::<()>(&raw mut (*this).assembler, std::ptr::null_mut::<AssemblerVariableReducer>());
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            phase = AssemblerGraphVisitor::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<EmitProjectionReducerGraphVisitorGraphVisitor>::visit_graph::<AssemblerGraphVisitor>(
            &raw mut (*phase).base_reducer_stack,
        );
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_branch_elimination_reducer_machine_optimization_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerBranchEliminationReducerMachineOptimizationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitorStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::visit_graph::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_branch_elimination_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerBranchEliminationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>::visit_graph::<AssemblerBranchEliminationReducer>(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_dead_code_elimination_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerDeadCodeEliminationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>::visit_graph_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_dead_code_elimination_reducer(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_duplication_optimization_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerDuplicationOptimizationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>::visit_graph::<AssemblerDuplicationOptimizationReducer>(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_instruction_selection_normalization_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerInstructionSelectionNormalizationReducerGraphVisitor::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
            >,
        >::visit_graph::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>(
            &raw mut (*phase).base_reducer_stack,
        );
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_late_load_elimination_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerLateLoadEliminationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>::visit_graph_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_late_load_elimination_reducer(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_load_store_simplification_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerLoadStoreSimplificationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>>::visit_graph::<AssemblerLoadStoreSimplificationReducer>(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_loop_peeling_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerLoopPeelingReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<LoopPeelingReducerAssembler>::visit_graph::<AssemblerLoopPeelingReducer>(
            &raw mut (*phase).base_reducer_stack,
        );
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_machine_lowering_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerMachineLoweringReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>::visit_graph::<
            AssemblerMachineLoweringReducer,
        >(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_machine_optimization_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerMachineOptimizationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>::visit_graph::<
            AssemblerMachineOptimizationReducer,
        >(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_select_lowering_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerSelectLoweringReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>::visit_graph::<
            AssemblerSelectLoweringReducer,
        >(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_store_store_elimination_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerStoreStoreEliminationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>::visit_graph_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_store_store_elimination_reducer(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_value_numbering_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerValueNumberingReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>::visit_graph::<
            AssemblerValueNumberingReducer,
        >(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_wasm_load_elimination_reducer(this: *mut Self) {
        rt::object!(
            phase = AssemblerWasmLoadEliminationReducer::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>::visit_graph_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_load_elimination_reducer(&raw mut (*phase).base_reducer_stack);
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq(&raw const begin, end) {
            {
                let parts = SmallMapIteratorString::deref(&raw const begin);
                let captured = &raw mut (*parts).second;
                rt::object!(temp = SetOpIndexAllocator::construct_move(&raw mut (*captured).generated_output));
                let range = Graph::all_operation_indices((*this).graph);
                let mut begin_2 = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
                let end_2 = iterator_range::<OpIndexIterator>::end_2(&raw const range);
                while begin_2.ne(end_2) {
                    let index = begin_2.deref();
                    let origin =
                        *GrowingOpIndexSidetable::<OpIndex>::index(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_5(&raw mut (*captured).generated_output, &raw const index);
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn get_parameter_count(this: *const Self) -> i32 {
        <SmallVector<OpIndex, 4>>::size(&raw const (*this).parameters) as i32
    }

    #[inline]
    pub unsafe fn build_frame_state(this: *mut Self) -> OpIndex {
        rt::object!(builder = FrameStateDataBuilder::construct());
        // Closure
        FrameStateDataBuilder::add_input(
            builder,
            MachineType::AnyTagged(),
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::smi_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                Smi::from_int(0),
            )
            .base,
        );
        // TODO(nicohartmann@): Parameters, Context, Locals, Accumulator if
        // necessary.

        let function_info = Zone::make::<FrameStateFunctionInfo>(
            (*this).zone,
            FrameStateFunctionInfo::new(
                FrameStateType::UnoptimizedFunction,
                0,
                0,
                0,
                Handle::<SharedFunctionInfo>::new(),
                MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(Handle::<BytecodeArray>::new()),
                0,
                u32::MAX,
            ),
        );
        let frame_state_info = Zone::make::<FrameStateInfo>(
            (*this).zone,
            FrameStateInfo::new(BytecodeOffset::new(0), OutputFrameStateCombine::ignore(), function_info),
        ) as *const FrameStateInfo;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::frame_state(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            FrameStateDataBuilder::inputs(builder),
            FrameStateDataBuilder::inlined(builder),
            FrameStateDataBuilder::allocate_frame_state_data(builder, frame_state_info, (*this).zone),
        )
        .base
    }

    #[inline]
    pub unsafe fn capture(this: *mut Self, input: OpIndex, key: *const basic_string<i8>) -> OpIndex {
        {
            rt::temp!(t, CapturedOperation);
            let v = t.p();
            (*v).instance = this;
            (*v).input = input;
            let t_2: [OpIndex; 1] = [input];
            SetOpIndexAllocator::construct_with_il(
                &raw mut (*v).generated_output,
                initializer_list::<OpIndex> { __begin: &raw const t_2 as *const OpIndex, __size: 1 },
                rt::zeroed!(less<OpIndex>),
            );
            let a = t.live();
            CapturedOperation::assign_move(
                SmallMapCapturedOperation::index_string(&raw mut (*this).captured_operations, key),
                a,
            );
        }
        input
    }

    #[inline]
    pub unsafe fn get_capture(this: *const Self, key: *const basic_string<i8>) -> *const CapturedOperation {
        let it = SmallMapCapturedOperation::find_string_2(&raw const (*this).captured_operations, key);
        &raw const (*SmallMapConstIteratorStringMapSmallMapDefaultInit::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn count_op(this: *mut Self, opcode: Opcode) -> usize {
        let operations = Graph::all_operations(Self::graph(this));
        count_if::<OperationIterator<*mut Graph>, CountOpClosure>(
            iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const operations),
            iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const operations),
            CountOpClosure { opcode },
        ) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountOpClosure {
    pub opcode: Opcode,
}

impl CountOpClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation) -> bool { (*op).opcode == (*this).opcode }
}

impl CaptureHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).key); }
}

impl TestInstance {
    #[inline]
    pub unsafe fn capture_helper_for_macro(ret: *mut CaptureHelper, this: *mut Self, key: *const basic_string<i8>) {
        (*ret).instance = this;
        <basic_string<i8>>::construct_copy(&raw mut (*ret).key, key);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        (*this).data = data;
        (*this).assembler =
            make_unique_0_assembler(data, PipelineData::graph((*this).data), PipelineData::graph((*this).data), zone);
        (*this).graph = PipelineData::graph((*this).data);
        (*this).stream = UniquePtrOfstream::new();
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).context = context;
        SmallMapCapturedOperation::construct(&raw mut (*this).captured_operations);
        <SmallVector<OpIndex, 4>>::construct_5(&raw mut (*this).parameters);
    }
}

impl rt::Destroy for TestInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance) { TestInstance::destroy(this) }
}

impl Construct for CapturedOperation {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CapturedOperation::construct(this) }
}

impl ConstructCopy<*mut CapturedOperation, 0, (), (), (), (), (), (), (), (), (), (), 0> for CapturedOperation {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CapturedOperation::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CapturedOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CapturedOperation::destroy(this) }
}

impl Asm<AssemblerVariableReducer> for TestInstance {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerVariableReducer { TestInstance::asm(this) }
}

impl builder::Call<Operation> for CountOpClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, op: *const Operation) -> bool { CountOpClosure::call(this, op) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
    pub zone_stats: ZoneStats,
    pub info: UniquePtrOptimizedCompilationInfo,
    pub pipeline_data: UniquePtrPipelineData,
}

impl ReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) = &raw const REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        ZoneStats::construct(
            &raw mut (*this).zone_stats,
            Zone::allocator(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            )),
        );
        (*this).info = UniquePtrOptimizedCompilationInfo::new();
        (*this).pipeline_data = UniquePtrPipelineData::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrPipelineData::destroy_2::<()>(&raw mut (*this).pipeline_data);
        UniquePtrOptimizedCompilationInfo::destroy_2::<()>(&raw mut (*this).info);
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph<Builder: Copy>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const Builder,
    ) where
        Builder: Call,
    {
        Self::initialize(this, false);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_with_is_wasm<Builder: Copy>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const Builder,
        is_wasm: bool,
    ) where
        Builder: Call,
    {
        Self::initialize(this, is_wasm);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure<Builder: Copy>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const Builder,
    ) where
        Builder: control_flow_unittest::Call,
    {
        Self::initialize(this, false);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph_register_representation_test_body_closure::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation<Builder: Copy>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const Builder,
    ) where
        Builder: duplication_optimization_reducer_unittest::Call,
    {
        Self::initialize(this, false);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph_register_representation::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_with_module<Builder: Copy>(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_count: i32,
        builder: *const Builder,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) where
        Builder: Call,
    {
        Self::initialize(this, true);
        PipelineData::set_is_wasm_function((*this).pipeline_data.arrow(), module, sig);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure_2(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
        module: *const WasmModule,
        sig: *const Signature<ValueType>,
    ) {
        Self::initialize(this, true);
        PipelineData::set_is_wasm_function((*this).pipeline_data.arrow(), module, sig);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            WithInternalIsolateMixinTestWithContext::native_context(
                this as *const WithInternalIsolateMixinTestWithContext,
            ),
        ));
        TestInstance::create_from_graph_register_representation::<
            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
        >(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            context,
        );
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, is_wasm: bool) {
        let test_info = UnitTest::current_test_info(UnitTest::get_instance());
        rt::object!(file_name = basic_stringstream::construct());
        let code_kind: CodeKind = if is_wasm { CodeKind::WASM_FUNCTION } else { CodeKind::FOR_TESTING_JS };
        let pipeline_kind: TurboshaftPipelineKind =
            if is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::JS };
        let p = rt::operator_new(size_of::<OptimizedCompilationInfo>()) as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::construct(
            p,
            basic_string_view::<i8, CharTraitsI8>::from_s(TestInfo::name(test_info)),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            code_kind,
            builtin::NoBuiltinId,
        );
        UniquePtrOptimizedCompilationInfo::reset::<()>(&raw mut (*this).info, p);
        let mut options = AssemblerOptions::default(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        ));
        options.is_wasm = is_wasm;
        let p_2 = rt::operator_new(size_of::<PipelineData>()) as *mut PipelineData;
        PipelineData::construct(
            p_2,
            &raw mut (*this).zone_stats,
            pipeline_kind,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            (*this).info.get(),
            &raw const options,
            NO_SOURCE_POSITION,
        );
        UniquePtrPipelineData::reset::<()>(&raw mut (*this).pipeline_data, p_2);
        PipelineData::initialize_graph_component(
            (*this).pipeline_data.arrow(),
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        UniquePtrPipelineData::reset::<()>(&raw mut (*this).pipeline_data, std::ptr::null_mut::<PipelineData>());
        UniquePtrOptimizedCompilationInfo::reset::<()>(
            &raw mut (*this).info,
            std::ptr::null_mut::<OptimizedCompilationInfo>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestVtable {
    pub destroy: unsafe fn(*mut ReducerTest),
    pub delete: unsafe fn(*mut ReducerTest),
    pub set_up: unsafe fn(*mut ReducerTest),
    pub tear_down: unsafe fn(*mut ReducerTest),
    pub test_body: unsafe fn(*mut ReducerTest),
    pub setup: unsafe fn(*mut ReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<ReducerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTestVtable {
        destroy: ReducerTest::destroy,
        delete: |p0| unsafe {
            ReducerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: ReducerTest::tear_down,
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl TestInstance {
    pub unsafe fn compile_with_builtin_pipeline(this: *mut Self, call_descriptor: *mut CallDescriptor) -> Handle<Code> {
        let test_info = UnitTest::current_test_info(UnitTest::get_instance());
        let code =
            Pipeline::generate_code_for_testing_pipeline_data((*this).data, call_descriptor, TestInfo::name(test_info));
        code.to_handle_checked()
    }

    pub unsafe fn compile_as_js_builtin(this: *mut Self) -> Handle<Code> {
        let parameter_count = <SmallVector<OpIndex, 4>>::size(&raw const (*this).parameters) as i32;
        let call_descriptor = Linkage::get_js_call_descriptor(
            Self::zone(this),
            false,
            parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        Self::compile_with_builtin_pipeline(this, call_descriptor)
    }
}
