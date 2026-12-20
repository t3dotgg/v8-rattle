// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/reducer-test.h

use crate::lib::set::SetOpIndexAllocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCapturedOperation, __tree_iterator, __tree_node_2};
use crate::opaque::__value_type;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_map::{SmallMapCapturedOperation, SmallMapIteratorString};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::{Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::handles::handles::{Handle, indirect_handle};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::wasm::wasm_module::WasmModule;
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{CapturedOperation, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerDeadCodeEliminationReducer;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};

impl TestInstance {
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
        GraphVisitor::<
            DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >,
        >::visit_graph_4::<AssemblerDeadCodeEliminationReducer>(rt::base_after::<AssemblerData, _, _>(phase));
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
}

impl ReducerTest {
    #[inline]
    pub unsafe fn create_from_graph_register_representation_test_body_closure(
        ret: *mut TestInstance,
        this: *mut Self,
        parameter_reps: ConstVector<RegisterRepresentation>,
        builder: *const WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
        module: *const WasmModule,
        sig: *const FunctionSig,
    ) {
        Self::initialize(this, true);
        PipelineData::set_is_wasm_function((*this).pipeline_data.arrow(), module, sig);
        let context = Handle::<Context>::from_handle::<NativeContext>(indirect_handle::<NativeContext>(
            TestWithNativeContext::native_context(this as *const TestWithNativeContext),
        ));
        TestInstance::create_from_graph_register_representation::<
            WasmLoadEliminationReducerTestWasmStructGetInterveningAtomicStoreTestTestBodyClosure,
        >(
            ret,
            (*this).pipeline_data.get(),
            parameter_reps,
            builder,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            context,
        );
    }
}
