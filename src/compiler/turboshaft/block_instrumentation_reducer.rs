// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h

use crate::lib::optional::optional;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::INT32_SIZE;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::NameRef;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerOpInterfaceBlockInstrumentationReducer,
    EmitProjectionReducer, GraphEmitter, New, Reduce, ReduceCatchBlockBegin, ReduceWith2Args, ReduceWith3Args,
    ReduceWith4Args, ReduceWith5Args, ReduceWith6Args, ReduceWith7Args, ReduceWith8Args, ReduceWith9Args,
    ReduceWithArgs, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, None_, OpIndex, OptionalOpIndex, V, Word32};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::Bind;
use crate::src::compiler::turboshaft::operations::{BranchOp, DidntThrowOp, LoadOpKind, ParameterOp, StructSetOpKind};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceLoadDictionaryFieldContinuation, ReduceOperation, ReduceOperationWith10Args, ReduceOperationWith11Args,
    ReduceOperationWith2Args, ReduceOperationWith3Args, ReduceOperationWith4Args, ReduceOperationWith5Args,
    ReduceOperationWith6Args, ReduceOperationWith7Args, ReduceOperationWith8Args, ReduceOperationWith9Args,
    ReduceOperationWithArgs, ReduceStoreContinuation, ReduceStructSetContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::CheckForNull;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::ModuleTypeIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockInstrumentationReducer {
    pub base: UniformReducerAdapter<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
        >,
    >,
    pub isolate: *mut Isolate,
    pub data: *mut BasicBlockProfilerData,
    pub on_heap_counters: bool,
    pub operations_emitted_in_current_block: usize,
    pub counters_array_handle: Handle<HeapObject>,
}

impl BlockInstrumentationReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::destroy(
            this as *mut UniformReducerAdapter<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBlockInstrumentationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBlockInstrumentationReducer
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapter::construct::<
            AssemblerBlockInstrumentationReducer,
            (),
            AssemblerBlockInstrumentationReducer,
            (),
            (),
            AssemblerBlockInstrumentationReducer,
            AssemblerBlockInstrumentationReducer,
        >(
            this as *mut UniformReducerAdapter<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >,
        );
        (*this).isolate = PipelineData::isolate(AssemblerBlockInstrumentationReducer::data(Self::asm(this)));
        (*this).data = OptimizedCompilationInfo::profiler_data(PipelineData::info(
            AssemblerBlockInstrumentationReducer::data(Self::asm(this)),
        ));
        (*this).on_heap_counters =
            !(*this).isolate.is_null() && Isolate::is_generating_embedded_builtins((*this).isolate);
        (*this).operations_emitted_in_current_block = 0;
        (*this).counters_array_handle = Handle::new();
        // DCHECK_NOT_NULL(data);
        if (*this).on_heap_counters {
            (*this).counters_array_handle = create_counters_array((*this).isolate);
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer::<AssemblerOpInterfaceBlockInstrumentationReducer>::bind(
            this as *mut ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
            new_block,
        );
        let block_number = Block::index(new_block).id() as i32;
        BasicBlockProfilerData::set_block_id((*this).data, block_number as usize, block_number);
        // Reset counter.
        (*this).operations_emitted_in_current_block = 0;
    }

    #[inline]
    pub unsafe fn reduce_operation_with_arg<Continuation: Copy, Args0: Copy>(this: *mut Self, args: Args0) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWithArgs<Args0, OpIndex, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWithArgs<Args0, OpIndex, (), (), (), (), (), ()>>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_3_args<Continuation: Copy, Args0: Copy, Args1: Copy, Args2: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith3Args<Args0, Args1, Args2, OpIndex, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith3Args<Args0, Args1, Args2, OpIndex, (), (), (), (), (), ()>>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_2_args<Continuation: Copy, Args0: Copy, Args1: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith2Args<Args0, Args1, OpIndex, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith2Args<Args0, Args1, OpIndex, (), (), (), (), (), ()>>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_bottom<
        Continuation: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        Args6: Copy,
        Args7: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith8Args<OpIndex, Args1, Args2, Args3, Args4, Args5, Args6, Args7, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith8Args<
            OpIndex,
            Args1,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
            Args7,
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assembler<
        Continuation: Copy,
        Args0: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: OpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith6Args<Args0, OpIndex, Args2, Args3, Args4, Args5, OpIndex, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith6Args<Args0, OpIndex, Args2, Args3, Args4, Args5, OpIndex, (), (), (), (), (), ()>>::reduce(<Continuation as New<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>), args, args_2, args_3, args_4, args_5, args_6)
    }

    #[inline]
    pub unsafe fn reduce_operation_with_4_args<Continuation: Copy, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith4Args<Args0, Args1, Args2, Args3, OpIndex, (), (), (), (), (), 0, ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith4Args<Args0, Args1, Args2, Args3, OpIndex, (), (), (), (), (), 0, ()>>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_2<
        Continuation: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        Args6: Copy,
        Args7: Copy,
        Args8: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
        args_9: Args8,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith9Args<
                OpIndex,
                OpIndex,
                Args2,
                Args3,
                Args4,
                Args5,
                Args6,
                Args7,
                Args8,
                UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                AssemblerBlockInstrumentationReducer,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
            >,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith9Args<
            OpIndex,
            OpIndex,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
            Args7,
            Args8,
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
        >>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_with_5_args<
        Continuation: Copy,
        Args0: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith5Args<Args0, Args1, Args2, Args3, Args4, OpIndex, (), (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith5Args<Args0, Args1, Args2, Args3, Args4, OpIndex, (), (), (), (), (), ()>>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_assembler_emit_projection_reducer<
        Continuation: Copy,
        Args1: Copy,
        Args2: Copy,
        Args3: Copy,
        Args4: Copy,
        Args5: Copy,
        Args6: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
    ) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + ReduceWith7Args<OpIndex, Args1, Args2, Args3, Args4, Args5, Args6, OpIndex, (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as ReduceWith7Args<
            OpIndex,
            Args1,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
        >>::reduce(
            <Continuation as New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >>::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation<Continuation: Copy>(this: *mut Self) -> OpIndex
    where
        Continuation: New<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            > + Reduce<OpIndex, (), (), (), (), ()>,
    {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        <Continuation as Reduce<OpIndex, (), (), (), (), ()>>::reduce(<Continuation as New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >>::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        ))
    }

    #[inline]
    pub unsafe fn reduce_operation_lazy_deopt_on_throw(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceLoadDictionaryFieldContinuation::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<_, _, _, _, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, DidntThrowOp, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }

    #[inline]
    pub unsafe fn reduce_operation_u8(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStoreContinuation::new(
            this as *mut LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        )
        .reduce_block_instrumentation_reducer(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_write_barrier_kind(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        // Those operations must be skipped here because we want to keep them at the
        // beginning of their blocks.
        let v = (*this).operations_emitted_in_current_block;
        (*this).operations_emitted_in_current_block = v.wrapping_add(1);
        if 0 == v {
            // If this is the first (non-skipped) operation in this block, emit
            // instrumentation.
            let block_number =
                Block::index(AssemblerBlockInstrumentationReducer::current_block(Self::asm(this))).id() as i32;
            Self::emit_block_instrumentation(this, block_number);
        }
        ReduceStructSetContinuation::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<_, _, _, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, (), (), AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[inline]
    pub unsafe fn reduce_parameter(
        this: *mut Self,
        parameter_index: i32,
        rep: RegisterRepresentation,
        debug_name: *const i8,
    ) -> V<Object> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_op_index(UniformReducerAdapter::reduce_parameter::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            ParameterOp,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            parameter_index,
            rep,
            debug_name,
        ))
    }

    #[inline]
    pub unsafe fn reduce_catch_block_begin(this: *mut Self) -> V<Any> {
        // Skip generic callback as we don't want to emit instrumentation BEFORE
        // this operation.
        V::from_v(EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_catch_block_begin::<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), ()>(this as *mut EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>))
    }

    #[inline]
    pub unsafe fn load_counter_value(this: *mut Self, block_number: i32) -> V<Word32> {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if (*this).on_heap_counters {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::offset_of_data_start());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // patch_basic_block_counters_reference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::indirect_load_constant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array =
                AssemblerOpInterfaceBlockInstrumentationReducer::heap_constant_heap_object::<
                    LoadStoreSimplificationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                    >,
                    Self,
                    _,
                    _,
                    _,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*this).counters_array_handle);
            V::<Word32>::from_op_index(AssemblerOpInterfaceBlockInstrumentationReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            ))
        } else {
            let counter_array = AssemblerOpInterfaceBlockInstrumentationReducer::word_ptr_constant::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BasicBlockProfilerData::counts((*this).data) as usize,
            );
            V::<Word32>::from_op_index(AssemblerOpInterfaceBlockInstrumentationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                offset_to_counter_value,
                MemoryRepresentation::uint32(),
            ))
        }
    }

    #[inline]
    pub unsafe fn store_counter_value(this: *mut Self, block_number: i32, value: V<Word32>) {
        let mut offset_to_counter_value = block_number.wrapping_mul(INT32_SIZE);
        if (*this).on_heap_counters {
            offset_to_counter_value = offset_to_counter_value.wrapping_add(ByteArray::offset_of_data_start());
            // Allocation is disallowed here, so rather than referring to an actual
            // counters array, create a reference to a special marker object. This
            // object will get fixed up later in the constants table (see
            // patch_basic_block_counters_reference). An important and subtle point: we
            // cannot use the root handle basic_block_counters_marker_handle() and
            // must create a new separate handle. Otherwise
            // MacroAssemblerBase::indirect_load_constant would helpfully emit a
            // root-relative load rather than putting this value in the constants
            // table where we expect it to be for patching.
            let counter_array =
                AssemblerOpInterfaceBlockInstrumentationReducer::heap_constant_heap_object::<
                    LoadStoreSimplificationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                    >,
                    Self,
                    _,
                    _,
                    _,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*this).counters_array_handle);
            AssemblerOpInterfaceBlockInstrumentationReducer::store::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                _,
                _,
                _,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                value.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint32(),
                WriteBarrierKind::NoWriteBarrier,
                offset_to_counter_value,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        } else {
            let counter_array = AssemblerOpInterfaceBlockInstrumentationReducer::word_ptr_constant::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
                Self,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BasicBlockProfilerData::counts((*this).data) as usize,
            );
            AssemblerOpInterfaceBlockInstrumentationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                counter_array.base,
                value.base,
                MemoryRepresentation::uint32(),
                offset_to_counter_value,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_block_instrumentation(this: *mut Self, block_number: i32) {
        // Load the current counter value from the array.
        let value = Self::load_counter_value(this, block_number);
        // Increment the counter value.
        let incremented_value = AssemblerOpInterfaceBlockInstrumentationReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(value),
            ConstOrV::new(1),
        );
        // Branchless saturation, because we don't want to introduce additional
        // control flow here.
        let overflow = AssemblerOpInterfaceBlockInstrumentationReducer::uint32_less_than(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(incremented_value),
            ConstOrV::<Word32, u32>::from_v(value),
        );
        let overflow_mask = AssemblerOpInterfaceBlockInstrumentationReducer::word32_sub(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::new(0),
            ConstOrV::<Word32, u32>::from_v(overflow),
        );
        let saturated_value = AssemblerOpInterfaceBlockInstrumentationReducer::word32_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(incremented_value),
            ConstOrV::<Word32, u32>::from_v(overflow_mask),
        );
        // Store the incremented counter value back into the array.
        Self::store_counter_value(this, block_number, saturated_value);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        let true_id = Block::index((*branch).if_true).id() as i32;
        let false_id = Block::index((*branch).if_false).id() as i32;
        BasicBlockProfilerData::add_branch((*this).data, true_id, false_id);
        V::from_op_index(UniformReducerAdapter::reduce_input_graph_branch_op_index::<
            AssemblerBlockInstrumentationReducer,
            List1,
            Self,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            ig_index.base,
            branch,
        ))
    }
}

rt::forward!(BlockInstrumentationReducer as Destroy: destroy(this: *mut Self) = Self::destroy);
rt::forward!(BlockInstrumentationReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(BlockInstrumentationReducer as Bind<(), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, new_block: *mut Block) = Self::bind);

impl<Args0: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWithArgs<Args0, N, Continuation, (), (), (), (), (), (), (), (), ()> for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWithArgs<Args0, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_with_arg::<Continuation, Args0>(this, args)
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith3Args<Args0, Args1, Args2, N, Continuation, (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith3Args<Args0, Args1, Args2, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_with_3_args::<Continuation, Args0, Args1, Args2>(
            this, args, args_2, args_3,
        )
    }
}

impl<Args0: Copy, Args1: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith2Args<Args0, Args1, N, Continuation, (), (), (), (), (), (), (), (), ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith2Args<Args0, Args1, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: Args1) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_with_2_args::<Continuation, Args0, Args1>(this, args, args_2)
    }
}

impl<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    Args6: Copy,
    Args7: Copy,
    const N: u8,
    Continuation: Copy,
>
    ReduceOperationWith8Args<
        OpIndex,
        Args1,
        Args2,
        Args3,
        Args4,
        Args5,
        Args6,
        Args7,
        N,
        Continuation,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith8Args<OpIndex, Args1, Args2, Args3, Args4, Args5, Args6, Args7, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_stack_bottom::<
            Continuation,
            Args1,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
            Args7,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl<Args0: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith6Args<Args0, OpIndex, Args2, Args3, Args4, Args5, N, Continuation, (), (), (), (), (), (), ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith6Args<Args0, OpIndex, Args2, Args3, Args4, Args5, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: OpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_assembler::<Continuation, Args0, Args2, Args3, Args4, Args5>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith4Args<Args0, Args1, Args2, Args3, N, Continuation, (), (), (), (), (), (), (), 0, ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith4Args<Args0, Args1, Args2, Args3, OpIndex, (), (), (), (), (), 0, ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_with_4_args::<Continuation, Args0, Args1, Args2, Args3>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    Args6: Copy,
    Args7: Copy,
    Args8: Copy,
    const N: u8,
    Continuation: Copy,
>
    ReduceOperationWith9Args<
        OpIndex,
        OpIndex,
        Args2,
        Args3,
        Args4,
        Args5,
        Args6,
        Args7,
        Args8,
        N,
        Continuation,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith9Args<
            OpIndex,
            OpIndex,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
            Args7,
            Args8,
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
        args_8: Args7,
        args_9: Args8,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_2::<Continuation, Args2, Args3, Args4, Args5, Args6, Args7, Args8>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith5Args<Args0, Args1, Args2, Args3, Args4, N, Continuation, (), (), (), (), (), (), (), (), (), ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith5Args<Args0, Args1, Args2, Args3, Args4, OpIndex, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_with_5_args::<Continuation, Args0, Args1, Args2, Args3, Args4>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy, Args6: Copy, const N: u8, Continuation: Copy>
    ReduceOperationWith7Args<
        OpIndex,
        Args1,
        Args2,
        Args3,
        Args4,
        Args5,
        Args6,
        N,
        Continuation,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + ReduceWith7Args<OpIndex, Args1, Args2, Args3, Args4, Args5, Args6, OpIndex, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
        args_5: Args4,
        args_6: Args5,
        args_7: Args6,
    ) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_assembler_emit_projection_reducer::<
            Continuation,
            Args1,
            Args2,
            Args3,
            Args4,
            Args5,
            Args6,
        >(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl<const N: u8, Continuation: Copy> ReduceOperation<N, Continuation, (), (), (), (), (), (), (), (), ()>
    for BlockInstrumentationReducer
where
    Continuation: New<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        > + Reduce<OpIndex, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation::<Continuation>(this)
    }
}

rt::forward!(BlockInstrumentationReducer as ReduceOperationWith11Args<ReduceStoreContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OptionalOpIndex, args_3: OpIndex, args_4: LoadOpKind, args_5: MemoryRepresentation, args_6: WriteBarrierKind, args_7: optional<u8>, args_8: i32, args_9: u8, args_10: bool, args_11: TrustedPointerTag) -> OpIndex = Self::reduce_operation_u8);
rt::forward!(BlockInstrumentationReducer as ReduceOperationWith10Args<OpIndex, OpIndex, OptionalOpIndex, ReduceStructSetContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>, (), (), (), (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OptionalOpIndex, args_4: *const StructType, args_5: ModuleTypeIndex, args_6: i32, args_7: CheckForNull, args_8: optional<u8>, args_9: WriteBarrierKind, args_10: StructSetOpKind) -> OpIndex = Self::reduce_operation_write_barrier_kind);
rt::forward!(BlockInstrumentationReducer as ReduceCatchBlockBegin<V<Any>, (), (), (), ()>: reduce_catch_block_begin(this: *mut Self) -> V<Any> = Self::reduce_catch_block_begin);

pub unsafe fn create_counters_array(isolate: *mut Isolate) -> Handle<HeapObject> {
    Handle::<HeapObject>::make_heap_object(
        ReadOnlyRoots::from_isolate(isolate).basic_block_counters_marker().base.base,
        isolate,
    )
}
