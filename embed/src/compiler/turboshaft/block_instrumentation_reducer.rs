// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/block-instrumentation-reducer.cc, src/compiler/turboshaft/block-instrumentation-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/block_instrumentation_reducer.rs, or alone.

use super::*;

impl BlockInstrumentationReducer {
    #[inline]
    pub unsafe fn reduce_operation_frame_state<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceFrameState<
                Args0,
                GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
                (),
                (),
                (),
                (),
                (),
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
        ReduceFrameStateContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<Args0, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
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
        ReduceMajorGCForCompilerTestingContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ()>()
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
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
        ReduceSimd128LoadTransformContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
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
        ReduceSimd128MoveLaneContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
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
        ReduceSimd256LoadTransformContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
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
        ReduceTaggedBitcastContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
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
        ReduceWord64Add3Continuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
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
        ReduceWord64AddSub128BinopContinuation::<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>>::new(this as *mut LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, AssemblerBlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, (), (), GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>(args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(BlockInstrumentationReducer as Bind<(), (), (), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, new_block: *mut Block) = Self::bind);

impl<Args0: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<
        Args0,
        ReduceFrameStateContinuation<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for BlockInstrumentationReducer
where
    GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>: ReduceFrameState<
            Args0,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        BlockInstrumentationReducer::reduce_operation_frame_state::<Args0>(this, args, args_2, args_3)
    }
}
