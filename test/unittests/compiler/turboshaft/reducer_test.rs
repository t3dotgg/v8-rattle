// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.cc, test/unittests/compiler/turboshaft/reducer-test.h

use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::zone::zone::Zone;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo, UnitTest};
#[cfg(feature = "unittests")]
use crate::lib::set::SetOpIndexAllocator;
#[cfg(feature = "unittests")]
use crate::lib::tree::TreeNodeCapturedOperation;
#[cfg(feature = "unittests")]
use crate::src::base::small_map::{SmallMapCapturedOperation, SmallMapConstIteratorStringMap, SmallMapIteratorString};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceVariableReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::algorithm::count_if;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::make_unique_0_assembler;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Destroy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::fstream::ofstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::less;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{__tree_const_iterator, __tree_iterator, __tree_node_2, ne_tree_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::__value_type;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::iterator::iterator_range;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::SmallVector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::ConstVector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::assembler::AssemblerOptions;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::NO_SOURCE_POSITION;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::pipeline::Pipeline;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::{
    Asm_3, AssemblerData, Bind, BindReachable, CurrentBlock, Data, FinalizeLoop, GeneratingUnreachableOperations,
    InputGraph, OutputGraph,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::copying_phase::{
    Analyze, GraphVisitor, ModifiableInputGraph, SetCurrentOrigin, VisitBlockBody, VisitBlockTerminator,
    VisitOpAndUpdateMapping,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::{GraphOrigin, OpIndexIterator, OperationIterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{OpIndex, V};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::{Opcode, Operation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::phase::TurboshaftPipelineKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::zone_stats::ZoneStats;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle, indirect_handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::maybe_handles::MaybeHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code::Code;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code_kind::CodeKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::utils::BytecodeOffset;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::WasmModule;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstance {
    pub data: *mut PipelineData,
    pub assembler: unique_ptr<AssemblerVariableReducer, default_delete<AssemblerVariableReducer>>,
    pub graph: *mut Graph,
    pub stream: unique_ptr<ofstream, default_delete<ofstream>>,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub context: Handle<Context>,
    pub captured_operations: SmallMapCapturedOperation,
    pub parameters: SmallVector<OpIndex, 4>,
}

#[cfg(feature = "unittests")]
impl TestInstance {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<OpIndex, 4>>::destroy(&raw mut (*this).parameters);
        SmallMapCapturedOperation::destroy_string(&raw mut (*this).captured_operations);
        unique_ptr::<ofstream, default_delete<ofstream>>::destroy_ofstream(&raw mut (*this).stream);
        unique_ptr::<AssemblerVariableReducer, default_delete<AssemblerVariableReducer>>::destroy_2::<()>(
            &raw mut (*this).assembler,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedOperation {
    pub instance: *mut TestInstance,
    pub input: OpIndex,
    pub generated_output: SetOpIndexAllocator,
}

#[cfg(feature = "unittests")]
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
        let mut begin = SetOpIndexAllocator::begin_2(&raw const (*this).generated_output);
        let end = SetOpIndexAllocator::end_2(&raw const (*this).generated_output);
        while ne_tree_const_iterator::<OpIndex, __tree_node_2<OpIndex>>(begin, end) {
            let o = *__tree_const_iterator::<OpIndex, *mut __tree_node_2<OpIndex>>::deref::<OpIndex>(&raw const begin);
            let result = Operation::try_cast_mut::<Op, N>(Graph::get_mut(TestInstance::graph((*this).instance), o));
            if !result.is_null() {
                return result;
            }
            __tree_const_iterator::<OpIndex, *mut __tree_node_2<OpIndex>>::inc(&raw mut begin);
        }
        std::ptr::null::<Op>()
    }

    #[inline]
    pub unsafe fn get_as<Op: Copy, const N: u8>(this: *const Self) -> *const Op { Self::get_first::<Op, N>(this) }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const Operation {
        Graph::get_mut(
            TestInstance::graph((*this).instance),
            *__tree_const_iterator::<OpIndex, *mut __tree_node_2<OpIndex>>::deref::<OpIndex>(
                &SetOpIndexAllocator::begin_2(&raw const (*this).generated_output),
            ),
        )
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CapturedOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut CapturedOperation) { CapturedOperation::destroy(this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureHelper {
    pub instance: *mut TestInstance,
    pub key: string,
}

#[cfg(feature = "unittests")]
impl CaptureHelper {
    #[inline]
    pub unsafe fn assign(this: *mut Self, value: OpIndex) -> OpIndex {
        TestInstance::capture((*this).instance, value, &raw const (*this).key)
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CaptureHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureHelper) { CaptureHelper::destroy(this) }
}

#[cfg(feature = "unittests")]
impl CapturedOperation {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).input = OpIndex::new();
        SetOpIndexAllocator::construct(&raw mut (*this).generated_output);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).instance = (*other).instance;
        (*this).input = (*other).input;
        SetOpIndexAllocator::construct_move(&raw mut (*this).generated_output, &raw mut (*other).generated_output);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).instance = (*other).instance;
        (*this).input = (*other).input;
        SetOpIndexAllocator::assign_move_set_move::<__tree_node_2<OpIndex>>(
            &raw mut (*this).generated_output,
            &raw mut (*other).generated_output,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetOpIndexAllocator::destroy_2(&raw mut (*this).generated_output); }
}

#[cfg(feature = "unittests")]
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
                AssemblerOpInterfaceVariableReducer::parameter_register_representation_2::<
                    AssemblerOpInterfaceVariableReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(ret)),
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
    pub unsafe fn create_from_graph_register_representation_pipeline_data(
        ret: *mut Self,
        data: *mut PipelineData,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: impl Fn(*mut Self) + Copy,
        isolate: *mut Isolate,
        zone: *mut Zone,
        context: Handle<Context>,
    ) {
        Self::construct(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = AssemblerVariableReducer::new_block(Self::asm(ret));
        AssemblerVariableReducer::bind(Self::asm(ret), start_block);
        for i in 0..parameter_reps.size() {
            <SmallVector<OpIndex, 4>>::push_back(
                &raw mut (*ret).parameters,
                AssemblerOpInterfaceVariableReducer::parameter_register_representation_2::<
                    AssemblerOpInterfaceVariableReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(ret)),
                    i as i32,
                    *parameter_reps.index(i),
                    std::ptr::null::<i8>(),
                ),
            );
        }
        builder(ret);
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
        Builder: Call_2,
    {
        Self::construct(ret, data, isolate, zone, context);
        let _instance = rt::guard(ret);
        // Generate a function prolog
        let start_block = AssemblerVariableReducer::new_block(Self::asm(ret));
        AssemblerVariableReducer::bind(Self::asm(ret), start_block);
        for i in 0..parameter_reps.size() {
            <SmallVector<OpIndex, 4>>::push_back(
                &raw mut (*ret).parameters,
                AssemblerOpInterfaceVariableReducer::parameter_register_representation_2::<
                    AssemblerOpInterfaceVariableReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(ret)),
                    i as i32,
                    *parameter_reps.index(i),
                    std::ptr::null::<i8>(),
                ),
            );
        }
        <Builder as Call_2>::call(builder, ret);
        // Need to clear the Assembler before returning so that we don't end up with
        // multiple Assemblers alive later.
        Self::clear_assembler(ret);
        core::mem::forget(_instance);
    }

    #[inline]
    pub unsafe fn run<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        T: rt::Destroy
            + Construct
            + ModifiableInputGraph
            + OutputGraph
            + InputGraph
            + SetCurrentOrigin
            + Bind
            + FinalizeLoop
            + CurrentBlock
            + BindReachable
            + GeneratingUnreachableOperations
            + Data,
        GraphVisitor<U>: VisitBlockBody<(), ()> + VisitOpAndUpdateMapping<()> + VisitBlockTerminator<V, W>,
    {
        rt::object!(
            T,
            phase = <T as Construct>::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<U>::visit_graph_2::<T, (), (), V, W>(rt::base_after::<AssemblerData, _, _>(phase));
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq::<
            __tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>,
        >(&raw const begin, end)
        {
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
                        *GrowingOpIndexSidetable::<OpIndex>::index_mut(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_copy_op_index(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_3<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        T: rt::Destroy
            + Construct_2
            + ModifiableInputGraph
            + OutputGraph
            + InputGraph
            + SetCurrentOrigin
            + Bind
            + FinalizeLoop
            + CurrentBlock
            + BindReachable
            + GeneratingUnreachableOperations
            + Data,
        GraphVisitor<U>: VisitBlockBody<(), ()> + VisitOpAndUpdateMapping<()>,
    {
        rt::object!(
            T,
            phase = <T as Construct_2>::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<U>::visit_graph_3::<T, V>(rt::base_after::<AssemblerData, _, _>(phase));
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq::<
            __tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>,
        >(&raw const begin, end)
        {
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
                        *GrowingOpIndexSidetable::<OpIndex>::index_mut(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_copy_op_index(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn run_2<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        T: rt::Destroy
            + Construct_3
            + ModifiableInputGraph
            + OutputGraph
            + InputGraph
            + SetCurrentOrigin
            + Bind
            + FinalizeLoop
            + CurrentBlock
            + BindReachable
            + GeneratingUnreachableOperations
            + Data,
        U: Analyze<()>,
        GraphVisitor<U>: VisitBlockBody<V, W> + VisitOpAndUpdateMapping<V> + VisitBlockTerminator<V, W>,
    {
        rt::object!(
            T,
            phase = <T as Construct_3>::construct(
                (*this).data,
                Self::graph(this),
                Graph::get_or_create_companion(Self::graph(this)),
                (*this).zone
            )
        );
        GraphVisitor::<U>::visit_graph::<U, (), T, V, W, V, W>(rt::base_after::<AssemblerData, _, _>(phase));
        // Map all captured inputs.
        let mut begin = SmallMapCapturedOperation::begin(&raw mut (*this).captured_operations);
        let end = SmallMapCapturedOperation::end(&raw mut (*this).captured_operations);
        while !SmallMapIteratorString::eq::<
            __tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>,
        >(&raw const begin, end)
        {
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
                        *GrowingOpIndexSidetable::<OpIndex>::index_mut(Graph::operation_origins((*this).graph), index);
                    if SetOpIndexAllocator::contains::<__tree_node_2<OpIndex>, (), ()>(temp, &raw const origin) {
                        SetOpIndexAllocator::insert_copy_op_index(
                            &raw mut (*captured).generated_output,
                            &raw const index,
                        );
                    }
                    OpIndexIterator::inc(&raw mut begin_2);
                }
            }
            SmallMapIteratorString::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn get_parameter<T: Copy>(this: *mut Self, index: i32) -> V<T> {
        V::<T>::from_op_index(*<SmallVector<OpIndex, 4>>::index_mut(&raw mut (*this).parameters, index as usize))
    }

    #[inline]
    pub unsafe fn capture_v<T: Copy>(this: *mut Self, input: V<T>, key: *const string) -> V<T> {
        V::<T>::cast_op_index(Self::capture(this, input.base, key))
    }

    #[inline]
    pub unsafe fn get_captured_as<Op: Copy, const N: u8>(this: *const Self, key: *const string) -> *const Op {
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
        AssemblerOpInterfaceVariableReducer::heap_constant_no_hole::<Context>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            (*this).context,
        )
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut AssemblerVariableReducer { Self::asm(this) }

    #[inline]
    pub unsafe fn clear_assembler(this: *mut Self) {
        unique_ptr::<AssemblerVariableReducer, default_delete<AssemblerVariableReducer>>::reset::<()>(
            &raw mut (*this).assembler,
            std::ptr::null_mut::<AssemblerVariableReducer>(),
        );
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
            AssemblerOpInterfaceVariableReducer::smi_constant_3(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        AssemblerOpInterfaceVariableReducer::frame_state_any_frame_state::<AssemblerOpInterfaceVariableReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FrameStateDataBuilder::inputs(builder),
            FrameStateDataBuilder::inlined(builder),
            FrameStateDataBuilder::allocate_frame_state_data(builder, frame_state_info, (*this).zone),
        )
        .base
    }

    #[inline]
    pub unsafe fn capture(this: *mut Self, input: OpIndex, key: *const string) -> OpIndex {
        {
            rt::temp!(t, CapturedOperation);
            let v = t.p();
            (*v).instance = this;
            (*v).input = input;
            let t_2: [OpIndex; 1] = [input];
            SetOpIndexAllocator::construct_with_il(
                &raw mut (*v).generated_output,
                initializer_list::<OpIndex>::of(&raw const t_2),
                rt::zeroed!(less<OpIndex>),
            );
            let a = t.live();
            CapturedOperation::assign_move(
                SmallMapCapturedOperation::index(&raw mut (*this).captured_operations, key),
                a,
            );
        }
        input
    }

    #[inline]
    pub unsafe fn get_capture(this: *const Self, key: *const string) -> *const CapturedOperation {
        let it = SmallMapCapturedOperation::find_string(&raw const (*this).captured_operations, key);
        &raw const (*SmallMapConstIteratorStringMap::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn count_op(this: *mut Self, opcode: Opcode) -> usize {
        let operations = Graph::all_operations_mut(Self::graph(this));
        count_if(
            iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const operations),
            iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const operations),
            move |op: *const Operation| (*op).opcode == opcode,
        ) as usize
    }
}

#[cfg(feature = "unittests")]
impl CaptureHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).key); }
}

#[cfg(feature = "unittests")]
impl TestInstance {
    #[inline]
    pub unsafe fn capture_helper_for_macro(ret: *mut CaptureHelper, this: *mut Self, key: *const string) {
        *ret = CaptureHelper { instance: this, key: string::new_copy(key) };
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
        (*this).stream = unique_ptr::<ofstream, default_delete<ofstream>>::new();
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).context = context;
        SmallMapCapturedOperation::construct(&raw mut (*this).captured_operations);
        <SmallVector<OpIndex, 4>>::construct::<{ INLINE_SIZE_4 }>(&raw mut (*this).parameters);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for TestInstance {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstance) { TestInstance::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(CapturedOperation as utility::Construct: construct(this: *mut Self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(CapturedOperation as ConstructMove<*mut CapturedOperation, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(CapturedOperation as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
pub trait Call: Sized {
    unsafe fn call(this: *const Self, asm: *mut TestInstance);
}

#[cfg(feature = "unittests")]
pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, asm: *mut TestInstance);
}

#[cfg(feature = "unittests")]
rt::forward!(TestInstance as Asm_3<AssemblerVariableReducer>: asm(this: *mut Self) -> *mut AssemblerVariableReducer = Self::asm);

pub trait Construct_2: Sized {
    unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    );
}

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    );
}

pub trait Construct_3: Sized {
    unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        input_graph: *mut Graph,
        output_graph: *mut Graph,
        phase_zone: *mut Zone,
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest {
    pub base: TestWithNativeContextAndZone,
    pub zone_stats: ZoneStats,
    pub info: unique_ptr<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>,
    pub pipeline_data: unique_ptr<PipelineData, default_delete<PipelineData>>,
}

#[cfg(feature = "unittests")]
impl ReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(REDUCER_TEST_VTABLE);
        ZoneStats::construct(
            &raw mut (*this).zone_stats,
            Zone::allocator(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        (*this).info = unique_ptr::<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>::new();
        (*this).pipeline_data = unique_ptr::<PipelineData, default_delete<PipelineData>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(REDUCER_TEST_VTABLE);
        unique_ptr::<PipelineData, default_delete<PipelineData>>::destroy_2::<()>(&raw mut (*this).pipeline_data);
        unique_ptr::<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>::destroy_2::<()>(
            &raw mut (*this).info,
        );
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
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
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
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
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn create_from_graph_register_representation_register_representation(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: impl Fn(*mut TestInstance) + Copy,
    ) {
        Self::initialize(this, false);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph_register_representation_pipeline_data(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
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
        Builder: Call_2,
    {
        Self::initialize(this, false);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph_register_representation::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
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
        sig: *const FunctionSig,
    ) where
        Builder: Call,
    {
        Self::initialize(this, true);
        PipelineData::set_is_wasm_function((*this).pipeline_data.arrow(), module, sig);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph::<Builder>(
            ret,
            (*this).pipeline_data.get(),
            parameter_count,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, is_wasm: bool) {
        let test_info = UnitTest::current_test_info(UnitTest::get_instance());
        rt::object!(file_name = stringstream::construct());
        let code_kind: CodeKind = if is_wasm { CodeKind::WASM_FUNCTION } else { CodeKind::FOR_TESTING_JS };
        let pipeline_kind: TurboshaftPipelineKind =
            if is_wasm { TurboshaftPipelineKind::Wasm } else { TurboshaftPipelineKind::JS };
        let p = rt::operator_new(size_of::<OptimizedCompilationInfo>()) as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::construct(
            p,
            string_view::from_s(TestInfo::name(test_info)),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            code_kind,
            builtin::NoBuiltinId,
        );
        unique_ptr::<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>::reset::<()>(
            &raw mut (*this).info,
            p,
        );
        let mut options =
            AssemblerOptions::default(TestWithNativeContext::isolate(this as *const TestWithNativeContext));
        options.is_wasm = is_wasm;
        let p_2 = rt::operator_new(size_of::<PipelineData>()) as *mut PipelineData;
        PipelineData::construct(
            p_2,
            &raw mut (*this).zone_stats,
            pipeline_kind,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            (*this).info.get(),
            &raw const options,
            NO_SOURCE_POSITION,
        );
        unique_ptr::<PipelineData, default_delete<PipelineData>>::reset::<()>(&raw mut (*this).pipeline_data, p_2);
        PipelineData::initialize_graph_component(
            (*this).pipeline_data.arrow(),
            std::ptr::null_mut::<SourcePositionTable>(),
            GraphOrigin::PureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        unique_ptr::<PipelineData, default_delete<PipelineData>>::reset::<()>(
            &raw mut (*this).pipeline_data,
            std::ptr::null_mut::<PipelineData>(),
        );
        unique_ptr::<OptimizedCompilationInfo, default_delete<OptimizedCompilationInfo>>::reset::<()>(
            &raw mut (*this).info,
            std::ptr::null_mut::<OptimizedCompilationInfo>(),
        );
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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
