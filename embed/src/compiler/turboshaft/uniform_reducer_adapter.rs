// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h
// What libv8.so has in another form than src/compiler/turboshaft/uniform_reducer_adapter.rs, or alone.

use super::*;
use crate::src::compiler::turboshaft::variable_reducer::ReduceGoto_2;

impl<Next: Copy> UniformReducerAdapter<Next> {
    #[inline]
    pub unsafe fn reduce_operation_frame_state<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        U: ReduceOperationWith3ArgsOpIndexVectorVector<Args0, ReduceFrameStateContinuation<T>, V, W, Y, Z, T2, T2_2>,
    {
        ReduceFrameStateContinuation::<Next>::new(this as *mut Next)
            .reduce::<Args0, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_load_op_index<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        Next: ReduceOperationWith7Args<ReduceLoadContinuation<T>, U, V, X, W, Y, Z>,
    {
        ReduceLoadContinuation::<Next>::new(this as *mut Next)
            .reduce::<UniformReducerAdapter<T>, Next, U, V, W, X, W, Y, Z>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            )
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
    ) -> OpIndex
    where
        U: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<T>, V, T2, T2_2, Y, Z, T2_3>,
    {
        ReduceMajorGCForCompilerTestingContinuation::<Next>::new(this as *mut Next)
            .reduce::<UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2, T2_3>()
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        ReduceSimd128LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
                args, args_2, args_3, args_4, args_5,
            )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<T>,
                V,
                W,
                Y,
                Z,
                T2,
                T2_2,
            >,
    {
        ReduceSimd128MoveLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2>(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                Args0,
                ReduceSimd256LoadTransformContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        ReduceSimd256LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<Args0, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
                args, args_2, args_3, args_4, args_5,
            )
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        U: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, V, W, Y, Z, T2, T2_2>,
    {
        ReduceTaggedBitcastContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2>(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        U: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<T>, Y, W, Z, T2_4, T2_2, T2_3>,
    {
        ReduceWord64Add3Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        ReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, UniformReducerAdapter<T>, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
                args, args_2, args_3, args_4, args_5,
            )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<W>,
                T2_2,
                Z,
                T2,
                T2_3,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceWord64AddSub128BinopContinuation::<Next>::reduce_input_graph_op_index_3::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(&mut ReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndexVectorVector<
                Vector<OpIndex>,
                ReduceFrameStateContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                (),
                (),
            >,
    {
        ReduceFrameStateContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            (),
            (),
        >(&mut ReduceFrameStateContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        Y: ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        ReduceGetContinuationPreservedEmbedderDataContinuation::<Next>::reduce_input_graph_get_continuation_preserved_embedder_data_op::<T, U, V, W, X, Y, Z, T2, T2_2, T2, (), T2_3, T2_4, ()>(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        Y: ReduceOperation<ReduceLoadRootRegisterContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        ReduceLoadRootRegisterContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2,
            (),
            T2_3,
            T2_4,
            (),
        >(&mut ReduceLoadRootRegisterContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
    {
        ReduceMajorGCForCompilerTestingContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2,
            (),
            T2_3,
            T2_4,
            (),
        >(&mut ReduceMajorGCForCompilerTestingContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
    {
        ReduceMakeTupleContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2,
            (),
            T2_3,
            T2_4,
            (),
        >(&mut ReduceMakeTupleContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<X>, Z, T2, T2_3, T2_4, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceRttCanonContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            (),
            (),
        >(&mut ReduceRttCanonContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceSimd128LoadTransformContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            (),
            (),
            T2_6,
        >(&mut ReduceSimd128LoadTransformContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceSimd128MoveLaneContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            (),
            (),
        >(&mut ReduceSimd128MoveLaneContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceSimd256LoadTransformContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            (),
            (),
            T2_6,
        >(&mut ReduceSimd256LoadTransformContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<X>, Z, T2, T2_3, T2_4, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceTaggedBitcastContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            (),
            (),
        >(&mut ReduceTaggedBitcastContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<X>, T2_3, T2, T2_4, T2_6, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceWord64Add3Continuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            (),
            (),
            T2_6,
        >(&mut ReduceWord64Add3Continuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceWord64AddSub128BinopContinuation::<Next>::reduce_input_graph_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            (),
            (),
            T2_6,
        >(&mut ReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        X: ReduceOperationWith7Args<ReduceLoadContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    {
        ReduceLoadContinuation::<Next>::reduce_input_graph_op_index_2::<T, U, V, W, X, Y, Z, T2, T2_2>(
            &mut ReduceLoadContinuation::<Next>::new(this as *mut Next),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_frame_state_2<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        U: ReduceOperationWith3ArgsOpIndexVectorVector<Args0, ReduceFrameStateContinuation<T>, V, W, Y, Z, T2, T2_2>,
    {
        Self::reduce_operation_frame_state::<Args0, T, U, V, W, X, Y, Z, T2, T2_2>(this, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_abort_csa_dcheck_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AbortCSADcheckOp,
                ReduceAbortCSADcheckContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AbortCSADcheckOp,
            ReduceAbortCSADcheckContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_allocate_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AllocateOp,
                ReduceAllocateContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AllocateOp,
            ReduceAllocateContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AnyConvertExternOp,
                ReduceAnyConvertExternContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AnyConvertExternOp,
            ReduceAnyConvertExternContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_arguments_length_arguments_length_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ArgumentsLengthOp,
                ReduceArgumentsLengthContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ArgumentsLengthOp,
            ReduceArgumentsLengthContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_atomic_rmw_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ArrayAtomicRMWOp,
                ReduceArrayAtomicRMWContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ArrayAtomicRMWOp,
            ReduceArrayAtomicRMWContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_get_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ArrayGetOp,
                ReduceArrayGetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ArrayGetOp,
            ReduceArrayGetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ArrayLengthOp,
                ReduceArrayLengthContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ArrayLengthOp,
            ReduceArrayLengthContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_set_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ArraySetOp,
                ReduceArraySetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ArraySetOp,
            ReduceArraySetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AssertNotNullOp,
                ReduceAssertNotNullContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AssertNotNullOp,
            ReduceAssertNotNullContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assume_map_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AssumeMapOp,
                ReduceAssumeMapContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AssumeMapOp,
            ReduceAssumeMapContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_rmw_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AtomicRMWOp,
                ReduceAtomicRMWContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AtomicRMWOp,
            ReduceAtomicRMWContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_atomic_word32_pair_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                AtomicWord32PairOp,
                ReduceAtomicWord32PairContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            AtomicWord32PairOp,
            ReduceAtomicWord32PairContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_binop_bigint_binop_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                BigIntBinopOp,
                ReduceBigIntBinopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            BigIntBinopOp,
            ReduceBigIntBinopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_comparison_bigint_comparison_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                BigIntComparisonOp,
                ReduceBigIntComparisonContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            BigIntComparisonOp,
            ReduceBigIntComparisonContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bigint_unary_bigint_unary_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                BigIntUnaryOp,
                ReduceBigIntUnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            BigIntUnaryOp,
            ReduceBigIntUnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_bitcast_word32_pair_to_float64_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                BitcastWord32PairToFloat64Op,
                ReduceBitcastWord32PairToFloat64Continuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            BitcastWord32PairToFloat64Op,
            ReduceBitcastWord32PairToFloat64Continuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_call_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CallOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CallOp,
                ReduceCallContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            CallOp,
            ReduceCallContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_3<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CatchBlockBeginOp,
                ReduceCatchBlockBeginContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            CatchBlockBeginOp,
            ReduceCatchBlockBeginContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ChangeOp,
                ReduceChangeContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                X,
                X,
                X,
                N,
                Y,
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
                (),
                (),
                (),
                Z,
                T2,
                Y,
                Y,
                Z,
                T2,
                Y,
            >,
    {
        <T as ReduceInputGraphOperation<
            ChangeOp,
            ReduceChangeContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            X,
            X,
            X,
            N,
            Y,
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
            (),
            (),
            (),
            Z,
            T2,
            Y,
            Y,
            Z,
            T2,
            Y,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ChangeOrDeoptOp,
                ReduceChangeOrDeoptContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ChangeOrDeoptOp,
            ReduceChangeOrDeoptContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_equals_internalized_string_check_equals_internalized_string_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckEqualsInternalizedStringOp,
                ReduceCheckEqualsInternalizedStringContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckEqualsInternalizedStringOp,
            ReduceCheckEqualsInternalizedStringContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_exception_op_index<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckExceptionOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckExceptionOp,
                ReduceCheckExceptionContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckExceptionOp,
            ReduceCheckExceptionContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_homomorphic_check_homomorphic_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckHomomorphicOp,
                ReduceCheckHomomorphicContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckHomomorphicOp,
            ReduceCheckHomomorphicContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maglev_type_check_maglev_type_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckMaglevTypeOp,
                ReduceCheckMaglevTypeContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckMaglevTypeOp,
            ReduceCheckMaglevTypeContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_maps_check_maps_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckMapsOp,
                ReduceCheckMapsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckMapsOp,
            ReduceCheckMapsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_check_turboshaft_type_of_2<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckTurboshaftTypeOfOp,
                ReduceCheckTurboshaftTypeOfContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckTurboshaftTypeOfOp,
            ReduceCheckTurboshaftTypeOfContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_checked_closure_checked_closure_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CheckedClosureOp,
                ReduceCheckedClosureContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CheckedClosureOp,
            ReduceCheckedClosureContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comment_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CommentOp,
                ReduceCommentContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CommentOp,
            ReduceCommentContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_compare_maps_compare_maps_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                CompareMapsOp,
                ReduceCompareMapsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            CompareMapsOp,
            ReduceCompareMapsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_comparison_3<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ComparisonOp,
                ReduceComparisonContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            ComparisonOp,
            ReduceComparisonContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertOp,
                ReduceConvertContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertOp,
            ReduceConvertContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_object_convert_js_primitive_to_object_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertJSPrimitiveToObjectOp,
                ReduceConvertJSPrimitiveToObjectContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertJSPrimitiveToObjectOp,
            ReduceConvertJSPrimitiveToObjectContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_convert_js_primitive_to_untagged_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertJSPrimitiveToUntaggedOp,
                ReduceConvertJSPrimitiveToUntaggedContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertJSPrimitiveToUntaggedOp,
            ReduceConvertJSPrimitiveToUntaggedContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_convert_js_primitive_to_untagged_or_deopt_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertJSPrimitiveToUntaggedOrDeoptOp,
                ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertJSPrimitiveToUntaggedOrDeoptOp,
            ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive_convert_untagged_to_js_primitive_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertUntaggedToJSPrimitiveOp,
                ReduceConvertUntaggedToJSPrimitiveContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertUntaggedToJSPrimitiveOp,
            ReduceConvertUntaggedToJSPrimitiveContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt_convert_word_to_smi_or_deopt_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConvertWordToSmiOrDeoptOp,
                ReduceConvertWordToSmiOrDeoptContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ConvertWordToSmiOrDeoptOp,
            ReduceConvertWordToSmiOrDeoptContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_dead_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DeadOp,
                ReduceDeadContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DeadOp,
            ReduceDeadContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_break_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DebugBreakOp,
                ReduceDebugBreakContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DebugBreakOp,
            ReduceDebugBreakContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_debug_print_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DebugPrintOp,
                ReduceDebugPrintContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DebugPrintOp,
            ReduceDebugPrintContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DeoptimizeOp,
                ReduceDeoptimizeContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DeoptimizeOp,
            ReduceDeoptimizeContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_deoptimize_if_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DeoptimizeIfOp,
                ReduceDeoptimizeIfContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DeoptimizeIfOp,
            ReduceDeoptimizeIfContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_didnt_throw_op_index<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DidntThrowOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DidntThrowOp,
                ReduceDidntThrowContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            DidntThrowOp,
            ReduceDidntThrowContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_double_array_min_max_double_array_min_max_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                DoubleArrayMinMaxOp,
                ReduceDoubleArrayMinMaxContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            DoubleArrayMinMaxOp,
            ReduceDoubleArrayMinMaxContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_ensure_writable_fast_elements_ensure_writable_fast_elements_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                EnsureWritableFastElementsOp,
                ReduceEnsureWritableFastElementsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            EnsureWritableFastElementsOp,
            ReduceEnsureWritableFastElementsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ExternConvertAnyOp,
                ReduceExternConvertAnyContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ExternConvertAnyOp,
            ReduceExternConvertAnyContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_fast_api_call_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FastApiCallOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FastApiCallOp,
                ReduceFastApiCallContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            FastApiCallOp,
            ReduceFastApiCallContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_find_ordered_hash_entry_find_ordered_hash_entry_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FindOrderedHashEntryOp,
                ReduceFindOrderedHashEntryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            FindOrderedHashEntryOp,
            ReduceFindOrderedHashEntryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float64_same_value_float64_same_value_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Float64SameValueOp,
                ReduceFloat64SameValueContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Float64SameValueOp,
            ReduceFloat64SameValueContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_binop_3<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FloatBinopOp,
                ReduceFloatBinopContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            FloatBinopOp,
            ReduceFloatBinopContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_is_float_is_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FloatIsOp,
                ReduceFloatIsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            FloatIsOp,
            ReduceFloatIsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_float_unary_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FloatUnaryOp,
                ReduceFloatUnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            FloatUnaryOp,
            ReduceFloatUnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_constant_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FrameConstantOp,
                ReduceFrameConstantContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            FrameConstantOp,
            ReduceFrameConstantContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                FrameStateOp,
                ReduceFrameStateContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            FrameStateOp,
            ReduceFrameStateContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_binop_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GenericBinopOp,
                ReduceGenericBinopContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            GenericBinopOp,
            ReduceGenericBinopContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericUnopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GenericUnopOp,
                ReduceGenericUnopContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            GenericUnopOp,
            ReduceGenericUnopContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_get_continuation_preserved_embedder_data_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GetContinuationPreservedEmbedderDataOp,
                ReduceGetContinuationPreservedEmbedderDataContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            GetContinuationPreservedEmbedderDataOp,
            ReduceGetContinuationPreservedEmbedderDataContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_get_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GlobalGetOp,
                ReduceGlobalGetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            GlobalGetOp,
            ReduceGlobalGetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_global_set_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GlobalSetOp,
                ReduceGlobalSetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            GlobalSetOp,
            ReduceGlobalSetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto_op_index_2<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                GotoOp,
                ReduceGotoContinuation<Next>,
                U,
                V,
                U,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                U,
                W,
                (),
                (),
                U,
                W,
                (),
                (),
                W,
                (),
                (),
                W,
                (),
                (),
                U,
                W,
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            GotoOp,
            ReduceGotoContinuation<Next>,
            U,
            V,
            U,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            U,
            W,
            (),
            (),
            U,
            W,
            (),
            (),
            W,
            (),
            (),
            W,
            (),
            (),
            U,
            W,
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                IsNullOp,
                ReduceIsNullContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            IsNullOp,
            ReduceIsNullContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_root_constant_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                IsRootConstantOp,
                ReduceIsRootConstantContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            IsRootConstantOp,
            ReduceIsRootConstantContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                JSStackCheckOp,
                ReduceJSStackCheckContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            JSStackCheckOp,
            ReduceJSStackCheckContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadOp,
                ReduceLoadContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                X,
                X,
                X,
                N,
                Y,
                (),
                (),
                (),
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Y,
                Z,
                T2,
                Y,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadOp,
            ReduceLoadContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            X,
            X,
            X,
            N,
            Y,
            (),
            (),
            (),
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Y,
            Z,
            T2,
            Y,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element_load_data_view_element_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadDataViewElementOp,
                ReduceLoadDataViewElementContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadDataViewElementOp,
            ReduceLoadDataViewElementContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_dictionary_field_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDictionaryFieldOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadDictionaryFieldOp,
                ReduceLoadDictionaryFieldContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadDictionaryFieldOp,
            ReduceLoadDictionaryFieldContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_external_pointer_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadExternalPointerOp,
                ReduceLoadExternalPointerContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadExternalPointerOp,
            ReduceLoadExternalPointerContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_field_by_index_load_field_by_index_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadFieldByIndexOp,
                ReduceLoadFieldByIndexContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadFieldByIndexOp,
            ReduceLoadFieldByIndexContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_message_load_message_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadMessageOp,
                ReduceLoadMessageContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadMessageOp,
            ReduceLoadMessageContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_argument_load_stack_argument_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadStackArgumentOp,
                ReduceLoadStackArgumentContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadStackArgumentOp,
            ReduceLoadStackArgumentContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_stack_pointer_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadStackPointerOp,
                ReduceLoadStackPointerContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadStackPointerOp,
            ReduceLoadStackPointerContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadTrustedPointerOp,
                ReduceLoadTrustedPointerContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadTrustedPointerOp,
            ReduceLoadTrustedPointerContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_typed_element_load_typed_element_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadTypedElementOp,
                ReduceLoadTypedElementContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadTypedElementOp,
            ReduceLoadTypedElementContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MajorGCForCompilerTestingOp,
                ReduceMajorGCForCompilerTestingContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                X,
                X,
                X,
                N,
                Y,
                Z,
                T2,
                Y,
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Y,
                Z,
                T2,
                Y,
            >,
    {
        <T as ReduceInputGraphOperation<
            MajorGCForCompilerTestingOp,
            ReduceMajorGCForCompilerTestingContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            X,
            X,
            X,
            N,
            Y,
            Z,
            T2,
            Y,
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Y,
            Z,
            T2,
            Y,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MakeTupleOp,
                ReduceMakeTupleContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                X,
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                Y,
                Z,
                T2,
                Y,
            >,
    {
        <T as ReduceInputGraphOperation<
            MakeTupleOp,
            ReduceMakeTupleContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            X,
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            Y,
            Z,
            T2,
            Y,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_maybe_grow_fast_elements_maybe_grow_fast_elements_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MaybeGrowFastElementsOp,
                ReduceMaybeGrowFastElementsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            MaybeGrowFastElementsOp,
            ReduceMaybeGrowFastElementsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_barrier_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MemoryBarrierOp,
                ReduceMemoryBarrierContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            MemoryBarrierOp,
            ReduceMemoryBarrierContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_copy_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MemoryCopyOp,
                ReduceMemoryCopyContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            MemoryCopyOp,
            ReduceMemoryCopyContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_memory_fill_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                MemoryFillOp,
                ReduceMemoryFillContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            MemoryFillOp,
            ReduceMemoryFillContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_arguments_elements_new_arguments_elements_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                NewArgumentsElementsOp,
                ReduceNewArgumentsElementsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            NewArgumentsElementsOp,
            ReduceNewArgumentsElementsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_array_new_array_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                NewArrayOp,
                ReduceNewArrayContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            NewArrayOp,
            ReduceNewArrayContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_new_cons_string_new_cons_string_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                NewConsStringOp,
                ReduceNewConsStringContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            NewConsStringOp,
            ReduceNewConsStringContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_null_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                NullOp,
                ReduceNullContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            NullOp,
            ReduceNullContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ObjectIsOp,
                ReduceObjectIsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ObjectIsOp,
            ReduceObjectIsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_object_is_numeric_value_object_is_numeric_value_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ObjectIsNumericValueOp,
                ReduceObjectIsNumericValueContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ObjectIsNumericValueOp,
            ReduceObjectIsNumericValueContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_osr_value_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                OsrValueOp,
                ReduceOsrValueContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            OsrValueOp,
            ReduceOsrValueContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_binop_3<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                OverflowCheckedBinopOp,
                ReduceOverflowCheckedBinopContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            OverflowCheckedBinopOp,
            ReduceOverflowCheckedBinopContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_overflow_checked_unary_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                OverflowCheckedUnaryOp,
                ReduceOverflowCheckedUnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            OverflowCheckedUnaryOp,
            ReduceOverflowCheckedUnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_parameter_parameter_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ParameterOp,
                ReduceParameterContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ParameterOp,
            ReduceParameterContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pause_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                PauseOp,
                ReducePauseContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            PauseOp,
            ReducePauseContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_pending_loop_phi_op_index<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PendingLoopPhiOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                PendingLoopPhiOp,
                ReducePendingLoopPhiContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            PendingLoopPhiOp,
            ReducePendingLoopPhiContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_phi_op_index<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PhiOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                PhiOp,
                ReducePhiContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            PhiOp,
            ReducePhiContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_prepare_for_loop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                PrepareForLoopOp,
                ReducePrepareForLoopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            PrepareForLoopOp,
            ReducePrepareForLoopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_process_wasm_argument_process_wasm_argument_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ProcessWasmArgumentOp,
                ReduceProcessWasmArgumentContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ProcessWasmArgumentOp,
            ReduceProcessWasmArgumentContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_projection_op_index<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProjectionOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ProjectionOp,
                ReduceProjectionContinuation<Next>,
                U,
                V,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            ProjectionOp,
            ReduceProjectionContinuation<Next>,
            U,
            V,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_retain_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                RetainOp,
                ReduceRetainContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            RetainOp,
            ReduceRetainContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_return_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ReturnOp,
                ReduceReturnContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ReturnOp,
            ReduceReturnContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_root_constant_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                RootConstantOp,
                ReduceRootConstantContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            RootConstantOp,
            ReduceRootConstantContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                RttCanonOp,
                ReduceRttCanonContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            RttCanonOp,
            ReduceRttCanonContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_runtime_abort_runtime_abort_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                RuntimeAbortOp,
                ReduceRuntimeAbortContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            RuntimeAbortOp,
            ReduceRuntimeAbortContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_same_value_same_value_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                SameValueOp,
                ReduceSameValueContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            SameValueOp,
            ReduceSameValueContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_continuation_preserved_embedder_data_set_continuation_preserved_embedder_data_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                SetContinuationPreservedEmbedderDataOp,
                ReduceSetContinuationPreservedEmbedderDataContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            SetContinuationPreservedEmbedderDataOp,
            ReduceSetContinuationPreservedEmbedderDataContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_set_stack_pointer_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                SetStackPointerOp,
                ReduceSetStackPointerContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            SetStackPointerOp,
            ReduceSetStackPointerContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_shift_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ShiftOp,
                ReduceShiftContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            ShiftOp,
            ReduceShiftContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_binop_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128BinopOp,
                ReduceSimd128BinopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
                X,
                Y,
                X,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128BinopOp,
            ReduceSimd128BinopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
            X,
            Y,
            X,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_constant_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ConstantOp,
                ReduceSimd128ConstantContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ConstantOp,
            ReduceSimd128ConstantContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_extract_lane_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ExtractLaneOp,
                ReduceSimd128ExtractLaneContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ExtractLaneOp,
            ReduceSimd128ExtractLaneContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_lane_memory_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128LaneMemoryOp,
                ReduceSimd128LaneMemoryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128LaneMemoryOp,
            ReduceSimd128LaneMemoryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_pair_deinterleave_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128LoadPairDeinterleaveOp,
                ReduceSimd128LoadPairDeinterleaveContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128LoadPairDeinterleaveOp,
            ReduceSimd128LoadPairDeinterleaveContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128LoadTransformOp,
                ReduceSimd128LoadTransformContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
                X,
                Y,
                X,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128LoadTransformOp,
            ReduceSimd128LoadTransformContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
            X,
            Y,
            X,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128MoveLaneOp,
                ReduceSimd128MoveLaneContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128MoveLaneOp,
            ReduceSimd128MoveLaneContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_reduce_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ReduceOp,
                ReduceSimd128ReduceContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ReduceOp,
            ReduceSimd128ReduceContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_replace_lane_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ReplaceLaneOp,
                ReduceSimd128ReplaceLaneContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ReplaceLaneOp,
            ReduceSimd128ReplaceLaneContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shift_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ShiftOp,
                ReduceSimd128ShiftContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ShiftOp,
            ReduceSimd128ShiftContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_shuffle_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128ShuffleOp,
                ReduceSimd128ShuffleContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128ShuffleOp,
            ReduceSimd128ShuffleContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_splat_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128SplatOp,
                ReduceSimd128SplatContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128SplatOp,
            ReduceSimd128SplatContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_ternary_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128TernaryOp,
                ReduceSimd128TernaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128TernaryOp,
            ReduceSimd128TernaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_test_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128TestOp,
                ReduceSimd128TestContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128TestOp,
            ReduceSimd128TestContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_unary_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd128UnaryOp,
                ReduceSimd128UnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd128UnaryOp,
            ReduceSimd128UnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_binop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256BinopOp,
                ReduceSimd256BinopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256BinopOp,
            ReduceSimd256BinopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_constant_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256ConstantOp,
                ReduceSimd256ConstantContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256ConstantOp,
            ReduceSimd256ConstantContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_extract128_lane_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256Extract128LaneOp,
                ReduceSimd256Extract128LaneContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256Extract128LaneOp,
            ReduceSimd256Extract128LaneContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256LoadTransformOp,
                ReduceSimd256LoadTransformContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
                X,
                Y,
                X,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256LoadTransformOp,
            ReduceSimd256LoadTransformContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
            X,
            Y,
            X,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shift_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256ShiftOp,
                ReduceSimd256ShiftContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256ShiftOp,
            ReduceSimd256ShiftContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufd_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256ShufdOp,
                ReduceSimd256ShufdContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256ShufdOp,
            ReduceSimd256ShufdContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_shufps_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256ShufpsOp,
                ReduceSimd256ShufpsContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256ShufpsOp,
            ReduceSimd256ShufpsContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_splat_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256SplatOp,
                ReduceSimd256SplatContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256SplatOp,
            ReduceSimd256SplatContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_ternary_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256TernaryOp,
                ReduceSimd256TernaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256TernaryOp,
            ReduceSimd256TernaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unary_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256UnaryOp,
                ReduceSimd256UnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256UnaryOp,
            ReduceSimd256UnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_unpack_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Simd256UnpackOp,
                ReduceSimd256UnpackContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Simd256UnpackOp,
            ReduceSimd256UnpackContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd_pack128_to256_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                SimdPack128To256Op,
                ReduceSimdPack128To256Continuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            SimdPack128To256Op,
            ReduceSimdPack128To256Continuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_pointer_greater_than_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StackPointerGreaterThanOp,
                ReduceStackPointerGreaterThanContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StackPointerGreaterThanOp,
            ReduceStackPointerGreaterThanContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_stack_slot_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StackSlotOp,
                ReduceStackSlotContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StackSlotOp,
            ReduceStackSlotContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_static_assert_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StaticAssertOp,
                ReduceStaticAssertContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StaticAssertOp,
            ReduceStaticAssertContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StoreOp,
                ReduceStoreContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                X,
                X,
                X,
                N,
                Y,
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Y,
                Z,
                T2,
                Y,
            >,
    {
        <T as ReduceInputGraphOperation<
            StoreOp,
            ReduceStoreContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            X,
            X,
            X,
            N,
            Y,
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Y,
            Z,
            T2,
            Y,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_data_view_element_store_data_view_element_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StoreDataViewElementOp,
                ReduceStoreDataViewElementContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StoreDataViewElementOp,
            ReduceStoreDataViewElementContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_message_store_message_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StoreMessageOp,
                ReduceStoreMessageContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StoreMessageOp,
            ReduceStoreMessageContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_typed_element_store_typed_element_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StoreTypedElementOp,
                ReduceStoreTypedElementContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StoreTypedElementOp,
            ReduceStoreTypedElementContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_as_wtf16_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringAsWtf16Op,
                ReduceStringAsWtf16Continuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringAsWtf16Op,
            ReduceStringAsWtf16Continuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_at_string_at_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringAtOp,
                ReduceStringAtContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringAtOp,
            ReduceStringAtContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_comparison_string_comparison_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringComparisonOp,
                ReduceStringComparisonContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringComparisonOp,
            ReduceStringComparisonContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_concat_string_concat_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringConcatOp,
                ReduceStringConcatContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringConcatOp,
            ReduceStringConcatContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_from_code_point_at_string_from_code_point_at_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringFromCodePointAtOp,
                ReduceStringFromCodePointAtContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringFromCodePointAtOp,
            ReduceStringFromCodePointAtContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_index_of_string_index_of_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringIndexOfOp,
                ReduceStringIndexOfContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringIndexOfOp,
            ReduceStringIndexOfContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_length_string_length_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringLengthOp,
                ReduceStringLengthContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringLengthOp,
            ReduceStringLengthContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_locale_compare_intl_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLocaleCompareIntlOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringLocaleCompareIntlOp,
                ReduceStringLocaleCompareIntlContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            StringLocaleCompareIntlOp,
            ReduceStringLocaleCompareIntlContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_or_oddball_strict_equal_string_or_oddball_strict_equal_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringOrOddballStrictEqualOp,
                ReduceStringOrOddballStrictEqualContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringOrOddballStrictEqualOp,
            ReduceStringOrOddballStrictEqualContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_prepare_for_get_code_unit_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringPrepareForGetCodeUnitOp,
                ReduceStringPrepareForGetCodeUnitContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringPrepareForGetCodeUnitOp,
            ReduceStringPrepareForGetCodeUnitContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_slice_string_slice_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringSliceOp,
                ReduceStringSliceContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringSliceOp,
            ReduceStringSliceContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_substring_string_substring_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringSubstringOp,
                ReduceStringSubstringContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StringSubstringOp,
            ReduceStringSubstringContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringToCaseIntlOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StringToCaseIntlOp,
                ReduceStringToCaseIntlContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            StringToCaseIntlOp,
            ReduceStringToCaseIntlContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_atomic_rmw_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StructAtomicRMWOp,
                ReduceStructAtomicRMWContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StructAtomicRMWOp,
            ReduceStructAtomicRMWContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StructGetOp,
                ReduceStructGetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StructGetOp,
            ReduceStructGetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                StructSetOp,
                ReduceStructSetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            StructSetOp,
            ReduceStructSetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_switch_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: u8,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                SwitchOp,
                ReduceSwitchContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                X,
                X,
                X,
                N,
                Y,
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            SwitchOp,
            ReduceSwitchContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            X,
            X,
            X,
            N,
            Y,
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TaggedBitcastOp,
                ReduceTaggedBitcastContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TaggedBitcastOp,
            ReduceTaggedBitcastContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tail_call_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TailCallOp,
                ReduceTailCallContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TailCallOp,
            ReduceTailCallContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric_2<T: Copy, U: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ToNumberOrNumericOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ToNumberOrNumericOp,
                ReduceToNumberOrNumericContinuation<Next>,
                U,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            ToNumberOrNumericOp,
            ReduceToNumberOrNumericContinuation<Next>,
            U,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_and_store_array_element_transition_and_store_array_element_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TransitionAndStoreArrayElementOp,
                ReduceTransitionAndStoreArrayElementContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TransitionAndStoreArrayElementOp,
            ReduceTransitionAndStoreArrayElementContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_transition_elements_kind_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TransitionElementsKindOp,
                ReduceTransitionElementsKindContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TransitionElementsKindOp,
            ReduceTransitionElementsKindContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_transition_elements_kind_or_check_map_transition_elements_kind_or_check_map_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TransitionElementsKindOrCheckMapOp,
                ReduceTransitionElementsKindOrCheckMapContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TransitionElementsKindOrCheckMapOp,
            ReduceTransitionElementsKindOrCheckMapContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_trap_if_trap_if_op_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TrapIfOp,
                ReduceTrapIfContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TrapIfOp,
            ReduceTrapIfContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_untagged_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TruncateJSPrimitiveToUntaggedOp,
                ReduceTruncateJSPrimitiveToUntaggedContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TruncateJSPrimitiveToUntaggedOp,
            ReduceTruncateJSPrimitiveToUntaggedContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TruncateJSPrimitiveToWord32OrDeoptOp,
                ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TruncateJSPrimitiveToWord32OrDeoptOp,
            ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_try_change_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TryChangeOp,
                ReduceTryChangeContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TryChangeOp,
            ReduceTryChangeContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_array_length_typed_array_length_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                TypedArrayLengthOp,
                ReduceTypedArrayLengthContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            TypedArrayLengthOp,
            ReduceTypedArrayLengthContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_unreachable_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                UnreachableOp,
                ReduceUnreachableContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            UnreachableOp,
            ReduceUnreachableContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_array_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmAllocateArrayOp,
                ReduceWasmAllocateArrayContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmAllocateArrayOp,
            ReduceWasmAllocateArrayContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_allocate_struct_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmAllocateStructOp,
                ReduceWasmAllocateStructContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmAllocateStructOp,
            ReduceWasmAllocateStructContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_fx_arg_buffer_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmFXArgBufferOp,
                ReduceWasmFXArgBufferContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmFXArgBufferOp,
            ReduceWasmFXArgBufferContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_inc_coverage_counter_wasm_inc_coverage_counter_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmIncCoverageCounterOp,
                ReduceWasmIncCoverageCounterContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmIncCoverageCounterOp,
            ReduceWasmIncCoverageCounterContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_ref_func_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmRefFuncOp,
                ReduceWasmRefFuncContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmRefFuncOp,
            ReduceWasmRefFuncContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmStackCheckOp,
                ReduceWasmStackCheckContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmStackCheckOp,
            ReduceWasmStackCheckContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_trap_wasm_trap_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmTrapOp,
                ReduceWasmTrapContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmTrapOp,
            ReduceWasmTrapContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmTypeAnnotationOp,
                ReduceWasmTypeAnnotationContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmTypeAnnotationOp,
            ReduceWasmTypeAnnotationContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmTypeCastOp,
                ReduceWasmTypeCastContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmTypeCastOp,
            ReduceWasmTypeCastContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WasmTypeCheckOp,
                ReduceWasmTypeCheckContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WasmTypeCheckOp,
            ReduceWasmTypeCheckContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_weak_collection_get_weak_collection_get_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WeakCollectionGetOp,
                ReduceWeakCollectionGetContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WeakCollectionGetOp,
            ReduceWeakCollectionGetContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Word32PairBinopOp,
                ReduceWord32PairBinopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Word32PairBinopOp,
            ReduceWord32PairBinopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Word64Add3Op,
                ReduceWord64Add3Continuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
                X,
                Y,
                X,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
            >,
    {
        <T as ReduceInputGraphOperation<
            Word64Add3Op,
            ReduceWord64Add3Continuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
            X,
            Y,
            X,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Word64AddSub128BinopOp,
                ReduceWord64AddSub128BinopContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
                X,
                Y,
                X,
                X,
                Y,
                X,
                T2,
                X,
                Y,
                X,
            >,
    {
        <T as ReduceInputGraphOperation<
            Word64AddSub128BinopOp,
            ReduceWord64AddSub128BinopContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
            X,
            Y,
            X,
            X,
            Y,
            X,
            T2,
            X,
            Y,
            X,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_mul_wide_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: u8,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                Word64MulWideOp,
                ReduceWord64MulWideContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_4,
                N,
                T2,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
                X,
                X,
                Z,
                X,
                X,
                Z,
                T2,
                X,
                X,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            Word64MulWideOp,
            ReduceWord64MulWideContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_3,
            T2_4,
            T2_4,
            N,
            T2,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
            X,
            X,
            Z,
            X,
            X,
            Z,
            T2,
            X,
            X,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_3<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WordBinopOp,
                ReduceWordBinopContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            WordBinopOp,
            ReduceWordBinopContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_deopt_on_overflow_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WordBinopDeoptOnOverflowOp,
                ReduceWordBinopDeoptOnOverflowContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WordBinopDeoptOnOverflowOp,
            ReduceWordBinopDeoptOnOverflowContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: u8,
        T2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                WordUnaryOp,
                ReduceWordUnaryContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                (),
                T2,
                T2,
                T2,
                N,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                X,
                Y,
                Z,
                Z,
                X,
                Y,
                Z,
            >,
    {
        <T as ReduceInputGraphOperation<
            WordUnaryOp,
            ReduceWordUnaryContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            (),
            T2,
            T2,
            T2,
            N,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            X,
            Y,
            Z,
            Z,
            X,
            Y,
            Z,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_load_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        Next: ReduceOperationWith7Args<ReduceLoadContinuation<T>, U, V, X, W, Y, Z>,
    {
        Self::reduce_operation_load_op_index::<T, U, V, W, X, Y, Z>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
    ) -> OpIndex
    where
        U: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<T>, V, T2, T2_2, Y, Z, T2_3>,
    {
        Self::reduce_operation_major_gc_for_compiler_testing::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(this)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        Self::reduce_operation_simd128_load_transform_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<T>,
                V,
                W,
                Y,
                Z,
                T2,
                T2_2,
            >,
    {
        Self::reduce_operation_simd128_move_lane_op_index::<T, U, V, W, X, Y, Z, T2, T2_2>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform_2<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                Args0,
                ReduceSimd256LoadTransformContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        Self::reduce_operation_simd256_load_transform::<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        U: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<T>, V, W, Y, Z, T2, T2_2>,
    {
        Self::reduce_operation_tagged_bitcast_op_index::<T, U, V, W, X, Y, Z, T2, T2_2>(
            this, args, args_2, args_3, args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_add3_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        U: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<T>, Y, W, Z, T2_4, T2_2, T2_3>,
    {
        Self::reduce_operation_word64_add3_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, args, args_2, args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        U: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<T>,
                Y,
                W,
                Z,
                T2_4,
                T2_2,
                T2_3,
            >,
    {
        Self::reduce_operation_word64_add_sub128_binop_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_frame_state<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: ReduceOperationWith3ArgsOpIndexVectorVector<Args0, ReduceFrameStateContinuation<Next>, U, V, X, Y, Z, T2>,
    {
        <T as ReduceOperationWith3ArgsOpIndexVectorVector<
            Args0,
            ReduceFrameStateContinuation<Next>,
            U,
            V,
            X,
            Y,
            Z,
            T2,
        >>::reduce_operation(this as *mut T, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        T: ReduceOperationWith7Args<ReduceLoadContinuation<Next>, U, V, X, Y, Z, T2>,
    {
        <T as ReduceOperationWith7Args<ReduceLoadContinuation<Next>, U, V, X, Y, Z, T2>>::reduce_operation(
            this as *mut T,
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
    pub unsafe fn reduce_major_gc_for_compiler_testing<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
    ) -> OpIndex
    where
        T: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Next>, U, Z, T2, X, Y, T2_2>,
    {
        <T as ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Next>, U, Z, T2, X, Y, T2_2>>::reduce_operation(this as *mut T)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                Args0,
                ReduceSimd128LoadTransformContinuation<Next>,
                X,
                V,
                Y,
                T2_3,
                T2,
                T2_2,
            >,
    {
        <T as ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
            Args0,
            ReduceSimd128LoadTransformContinuation<Next>,
            X,
            V,
            Y,
            T2_3,
            T2,
            T2_2,
        >>::reduce_operation(this as *mut T, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<Next>,
                U,
                V,
                X,
                Y,
                Z,
                T2,
            >,
    {
        <T as ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
            ReduceSimd128MoveLaneContinuation<Next>,
            U,
            V,
            X,
            Y,
            Z,
            T2,
        >>::reduce_operation(this as *mut T, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                Args0,
                ReduceSimd256LoadTransformContinuation<Next>,
                X,
                V,
                Y,
                T2_3,
                T2,
                T2_2,
            >,
    {
        <T as ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
            Args0,
            ReduceSimd256LoadTransformContinuation<Next>,
            X,
            V,
            Y,
            T2_3,
            T2,
            T2_2,
        >>::reduce_operation(this as *mut T, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: ReduceOperationWith4Args<Args0, ReduceTaggedBitcastContinuation<Next>, U, V, X, Y, Z, T2>,
    {
        <T as ReduceOperationWith4Args<Args0, ReduceTaggedBitcastContinuation<Next>, U, V, X, Y, Z, T2>>::reduce_operation(this as *mut T, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_word64_add3<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        T: ReduceOperationWith3ArgsOpIndex<Args0, ReduceWord64Add3Continuation<Next>, X, V, Y, T2_3, T2, T2_2>,
    {
        <T as ReduceOperationWith3ArgsOpIndex<Args0, ReduceWord64Add3Continuation<Next>, X, V, Y, T2_3, T2, T2_2>>::reduce_operation(this as *mut T, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: ReduceOperationWith5ArgsOpIndex<
                Args0,
                ReduceWord64AddSub128BinopContinuation<Next>,
                X,
                V,
                Y,
                T2_3,
                T2,
                T2_2,
            >,
    {
        <T as ReduceOperationWith5ArgsOpIndex<
            Args0,
            ReduceWord64AddSub128BinopContinuation<Next>,
            X,
            V,
            Y,
            T2_3,
            T2,
            T2_2,
        >>::reduce_operation(this as *mut T, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_constant_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                ConstantOp,
                ReduceConstantContinuation<Next>,
                U,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                0,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        <T as ReduceInputGraphOperation<
            ConstantOp,
            ReduceConstantContinuation<Next>,
            U,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphOperation<
                LoadRootRegisterOp,
                ReduceLoadRootRegisterContinuation<Next>,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_5,
                T2_10,
                T2_11,
                0,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
                T2_7,
                T2_8,
                T2_9,
                T2_7,
                T2_8,
                T2_9,
                T2_6,
                T2_7,
                T2_8,
                T2_9,
            >,
    {
        <T as ReduceInputGraphOperation<
            LoadRootRegisterOp,
            ReduceLoadRootRegisterContinuation<Next>,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_5,
            T2_10,
            T2_11,
            0,
            T2_6,
            T2_7,
            T2_8,
            T2_9,
            T2_6,
            T2_7,
            T2_8,
            T2_9,
            T2_7,
            T2_8,
            T2_9,
            T2_7,
            T2_8,
            T2_9,
            T2_6,
            T2_7,
            T2_8,
            T2_9,
        >>::reduce_input_graph_operation(this as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<W>,
                T2_2,
                Z,
                T2,
                T2_3,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_word64_add_sub128_binop_op::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndexVectorVector<
                Vector<OpIndex>,
                ReduceFrameStateContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                (),
                (),
            >,
    {
        Self::reduce_input_graph_operation_frame_state_op_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_get_continuation_preserved_embedder_data_op_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        Y: ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        Self::reduce_input_graph_operation_get_continuation_preserved_embedder_data_op_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        Y: ReduceOperation<ReduceLoadRootRegisterContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        Self::reduce_input_graph_operation_load_root_register_op_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_op_index_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
    {
        Self::reduce_input_graph_operation_major_gc_for_compiler_testing_op_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<X>, Z, T2_3, T2_4, T2, (), ()>,
    {
        Self::reduce_input_graph_operation_make_tuple_op_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_op_index_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<X>, Z, T2, T2_3, T2_4, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_rtt_canon_op_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_simd128_load_transform_op_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_simd128_move_lane_op_op_index::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_simd256_load_transform_op_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_op_index_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<X>, Z, T2, T2_3, T2_4, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_tagged_bitcast_op_2::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<X>, T2_3, T2, T2_4, T2_6, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_word64_add3_op_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_op_index_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_6,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_word64_add_sub128_binop_op_2::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        X: ReduceOperationWith7Args<ReduceLoadContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    {
        Self::reduce_input_graph_operation_load_op::<T, U, V, W, X, Y, Z, T2, T2_2>(this, ig_index, operation)
    }
}

impl<Next: Copy> ReduceChangeContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphChange_2<U, V, W, X, Y, (), (), (), ()>,
    {
        <T as ReduceInputGraphChange_2<U, V, W, X, Y, (), (), (), ()>>::reduce_input_graph_change(
            (*this).this_ as *mut T,
            ig_index,
            operation,
        )
    }
}

impl<Next: Copy> ReduceFrameStateContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: ReduceFrameState<Args0, U, V, W, X, Y, Z, T2, T2_2>,
    {
        <T as ReduceFrameState<Args0, U, V, W, X, Y, Z, T2, T2_2>>::reduce_frame_state(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith3ArgsOpIndexVectorVector<
                Vector<OpIndex>,
                ReduceFrameStateContinuation<Y>,
                T2,
                T2_2,
                T2_4,
                T2_5,
                (),
                (),
            >,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_frame_state_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndexVectorVector<
                Vector<OpIndex>,
                ReduceFrameStateContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
            >,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_frame_state_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceGetContinuationPreservedEmbedderDataContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_op_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        Z: ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<Y>, T2, T2_4, T2_5, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_get_continuation_preserved_embedder_data_get_continuation_preserved_embedder_data_op_2::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_op<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex
    where
        Y: ReduceOperation_5<
                ReduceGetContinuationPreservedEmbedderDataContinuation<X>,
                Z,
                T2_5,
                T2_6,
                T2_3,
                T2_4,
                T2_7,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_get_continuation_preserved_embedder_data_op_index::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceGotoContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphGoto<U, V, W, X, Y, Z>,
    {
        <T as ReduceInputGraphGoto<U, V, W, X, Y, Z>>::reduce_input_graph_goto(
            (*this).this_ as *mut T,
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce<T: Copy, U: Copy, V: Copy, W: Copy>(self, args: *mut Block, args_2: bool) -> index::V<None_>
    where
        T: ReduceGoto<U, V, W, V>,
    {
        <T as ReduceGoto<U, V, W, V>>::reduce_goto(self.this_ as *mut T, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        ReduceGotoContinuation<T>: ReduceInputGraph<GotoOp, U, V, U, W, (), (), (), (), (), (), (), ()>,
        TypeInferenceReducer<T>: GetType + RefineTypeFromInputGraph,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_goto_op_index_2::<TypeInferenceReducer<T>, U, V, W, 0>(
            (*this).this_ as *mut UniformReducerAdapter<T>,
            ig_index,
            operation,
        )
    }
}

impl<Next: Copy> ReduceLoadContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        T: ReduceLoadWithArgs<U, V, W, X, Y, Z, T2, T2_2>,
    {
        <T as ReduceLoadWithArgs<U, V, W, X, Y, Z, T2, T2_2>>::reduce_load(
            self.this_ as *mut T,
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
    pub unsafe fn reduce_input_graph<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphLoad_2<U, V, W, X, Y, (), (), (), ()>,
    {
        <T as ReduceInputGraphLoad_2<U, V, W, X, Y, (), (), (), ()>>::reduce_input_graph_load(
            (*this).this_ as *mut T,
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        X: ReduceOperationWith7Args<ReduceLoadContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_2::<V, W, X, Y, Z, T2, T2_2>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<Next: Copy> ReduceLoadRootRegisterContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        Z: ReduceOperation<ReduceLoadRootRegisterContinuation<Y>, T2, T2_4, T2_5, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_load_root_register_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        Y: ReduceOperation<ReduceLoadRootRegisterContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_root_register_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceMajorGCForCompilerTestingContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        self,
    ) -> OpIndex
    where
        T: ReduceMajorGcForCompilerTesting<OpIndex, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    {
        <T as ReduceMajorGcForCompilerTesting<OpIndex, U, V, W, X, Y, Z, T2, T2_2, T2_3>>::reduce_major_gc_for_compiler_testing(self.this_ as *mut T)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
        Z: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Y>, T2, T2_4, T2_5, T2_2, (), ()>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_major_gc_for_compiler_testing_op_index_3::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_major_gc_for_compiler_testing_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceMakeTupleContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
        Z: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<Y>, T2, T2_4, T2_5, T2_2, (), ()>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_make_tuple_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_make_tuple_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceParameterContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphParameter_2<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    {
        <T as ReduceInputGraphParameter_2<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>>::reduce_input_graph_parameter(
            (*this).this_ as *mut T,
            ig_index,
            operation,
        )
    }
}

impl<Next: Copy> ReduceRttCanonContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<Y>, T2, T2_2, T2_4, T2_5, (), ()>,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_rtt_canon_op_index_3::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<X>, Z, T2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_rtt_canon_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceSimd128LoadTransformContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceSimd128LoadTransform<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        <T as ReduceSimd128LoadTransform<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::reduce_simd128_load_transform(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<Y>,
                T2_4,
                T2_2,
                T2_5,
                T2_7,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_simd128_load_transform_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_8,
                T2_6,
                T2_7,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd128_load_transform_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceSimd128MoveLaneContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: ReduceSimd128MoveLane<U, V, W, X, Y, Z, T2, T2_2>,
    {
        <T as ReduceSimd128MoveLane<U, V, W, X, Y, Z, T2, T2_2>>::reduce_simd128_move_lane(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<Y>,
                T2,
                T2_2,
                T2_4,
                T2_5,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_simd128_move_lane_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<X>,
                Z,
                T2,
                T2_3,
                T2_4,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd128_move_lane_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceSimd256LoadTransformContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceSimd256LoadTransform<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        <T as ReduceSimd256LoadTransform<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::reduce_simd256_load_transform(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<Y>,
                T2_4,
                T2_2,
                T2_5,
                T2_7,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_simd256_load_transform_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_8,
                T2_6,
                T2_7,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd256_load_transform_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceStoreContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphStore_2<U, V, W, X, Z, (), (), (), ()>,
    {
        <T as ReduceInputGraphStore_2<U, V, W, X, Z, (), (), (), ()>>::reduce_input_graph_store(
            (*this).this_ as *mut T,
            ig_index,
            operation,
        )
    }
}

impl<Next: Copy> ReduceTaggedBitcastContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: ReduceTaggedBitcast<Args0, U, V, W, X, Y, Z, T2, T2_2>,
    {
        <T as ReduceTaggedBitcast<Args0, U, V, W, X, Y, Z, T2, T2_2>>::reduce_tagged_bitcast(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<Y>, T2, T2_2, T2_4, T2_5, (), ()>,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_tagged_bitcast_op_index_3::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<X>, Z, T2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_tagged_bitcast_3::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceWord64Add3Continuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        T: ReduceWord64Add3<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        <T as ReduceWord64Add3<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::reduce_word64_add3(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex
    where
        Z: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<Y>, T2_4, T2_2, T2_5, T2_7, (), ()>,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_word64_add3_op_index_2::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<X>, T2_3, T2, T2_4, T2_8, T2_6, T2_7>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word64_add3_2::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceWord64AddSub128BinopContinuation<Next> {
    #[inline]
    pub unsafe fn reduce<
        Args0: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: ReduceWord64AddSub128Binop<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        <T as ReduceWord64AddSub128Binop<Args0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::reduce_word64_add_sub128_binop(
            self.this_ as *mut T,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphWord64AddSub128Binop_2<U, V, W, X, Y, Z, (), (), (), ()>,
    {
        <T as ReduceInputGraphWord64AddSub128Binop_2<U, V, W, X, Y, Z, (), (), (), ()>>::reduce_input_graph_word64_add_sub128_binop((*this).this_ as *mut T, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        Z: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<Y>,
                T2_4,
                T2_2,
                T2_5,
                T2_7,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
    {
        UniformReducerAdapter::<T>::reduce_input_graph_word64_add_sub128_binop_op_index_3::<
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
        >((*this).this_ as *mut UniformReducerAdapter<T>, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index_3<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<W>,
                T2_2,
                Z,
                T2,
                T2_3,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word64_add_sub128_binop_2::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<X>,
                T2_3,
                T2,
                T2_4,
                T2_8,
                T2_6,
                T2_7,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word64_add_sub128_binop_3::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
        >((*this).this_ as *mut GraphEmitter<StackBottom<T, U>>, ig_index, operation)
    }
}

impl<Next: Copy> ReduceWordBinopContinuation<Next> {
    #[inline]
    pub unsafe fn reduce_input_graph<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex
    where
        T: ReduceInputGraphWordBinop_2<U, V, W, X, T2, Z, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    {
        <T as ReduceInputGraphWordBinop_2<U, V, W, X, T2, Z, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>>::reduce_input_graph_word_binop((*this).this_ as *mut T, ig_index, operation)
    }
}

impl<T: Copy, U: Copy> ReduceChangeContinuation_2<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_op_index<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceChange<(), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_change_op_index::<V>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy> ReduceStoreContinuation_2<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_2<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceStore<index::V<None_>, (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_store_3::<V>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceWordBinopContinuation_2<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_op_index<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex
    where
        W: assembler::ReduceWordBinop<(), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word_binop_op_index::<V, W>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceCatchBlockBeginContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_2<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<(), (), ()>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_catch_block_begin_2::<V>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy> ReduceLoadContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_op_index<
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2_2, T2, T2_3, T2_4>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_3::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy> ReduceFrameStateContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceFrameState<Args0, X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_frame_state::<Args0, U, V, W, X, Y, Z>(self.this_, args, args_2, args_3)
    }
}

impl<T: Copy> ReduceLoadContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_op_index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        U: OutputGraph + Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceLoadWithArgs<X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_load::<U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<T: Copy> ReduceMajorGCForCompilerTestingContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(self) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceMajorGcForCompilerTesting<OpIndex, X, Y, (), (), (), (), Z, Z, ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_major_gc_for_compiler_testing::<U, V, W, X, Y, Z>(self.this_)
    }
}

impl<T: Copy> ReduceTaggedBitcastContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        U: OutputGraph + Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceTaggedBitcast<Args0, X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_tagged_bitcast::<Args0, U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy> ReduceSimd128LoadTransformContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_op_index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: OutputGraph + Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceSimd128LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_simd128_load_transform::<U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy> ReduceSimd128MoveLaneContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceSimd128MoveLane<X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_simd128_move_lane::<U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy> ReduceSimd256LoadTransformContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_op_index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: OutputGraph + Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceSimd256LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_simd256_load_transform::<U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy> ReduceWord64Add3Continuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceWord64Add3<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_word64_add3::<Args0, U, V, W, X, Y, Z>(self.this_, args, args_2, args_3)
    }
}

impl<T: Copy> ReduceWord64AddSub128BinopContinuation<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_2<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: Asm<U>,
        V: ReduceWord64AddSub128Binop<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
    {
        ValueNumberingReducer::<T>::reduce_word64_add_sub128_binop::<Args0, U, V, W, X, Y, Z>(
            self.this_, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceMajorGCForCompilerTestingContinuation<
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_3<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        MemoryOptimizationReducer<W>:
            ReduceMajorGcForCompilerTesting<index::V<None_>, (), (), (), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_major_gc_for_compiler_testing_3::<V, W>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceGotoContinuation<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        T: InputGraph + OutputGraph + Get,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_goto_3::<V, W, X, Y, Z>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceChangeOrDeoptContinuation<
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_op_index_3<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        W: assembler::ReduceChangeOrDeopt,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_change_or_deopt_3::<V, W>(
            (*this).this_ as *mut GraphEmitter<StackBottom<T, U>>,
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy>
    ReduceCatchBlockBeginContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn reduce_2(self) -> V<Object>
    where
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<(), (), ()>,
    {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_catch_block_begin_2::<()>(self.this_)
    }
}

impl<T: Copy, U: Copy>
    ReduceLoadContinuation<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_op_index<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2, (), (), ()>,
    {
        UniformReducerAdapter::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_load_op_index_3::<V, W, X, Y, Z, T2>((*this).this_ as *mut UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>, ig_index, operation)
    }
}

impl
    ReduceAbortCSADcheckContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_abort_csa_dcheck_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAllocateContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_allocate_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAnyConvertExternContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_any_convert_extern_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceArgumentsLengthContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_arguments_length_arguments_length_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceArrayAtomicRMWContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_array_atomic_rmw_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceArrayGetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_array_get_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceArrayLengthContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_array_length_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceArraySetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_array_set_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAssertNotNullContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_assert_not_null_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAssumeMapContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_assume_map_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAtomicRMWContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_atomic_rmw_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceAtomicWord32PairContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_atomic_word32_pair_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceBigIntBinopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_bigint_binop_bigint_binop_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceBigIntComparisonContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_bigint_comparison_bigint_comparison_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceBigIntUnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_bigint_unary_bigint_unary_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceBitcastWord32PairToFloat64Continuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_bitcast_word32_pair_to_float64_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceBranchContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_branch_op_index_3::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, 0, (), EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceChangeOrDeoptContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_change_or_deopt_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCheckEqualsInternalizedStringContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_check_equals_internalized_string_check_equals_internalized_string_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCheckHomomorphicContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_check_homomorphic_check_homomorphic_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCheckMaglevTypeContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_check_maglev_type_check_maglev_type_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCheckMapsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_check_maps_check_maps_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCheckedClosureContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_checked_closure_checked_closure_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCommentContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_comment_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceCompareMapsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_compare_maps_compare_maps_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToObjectContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_js_primitive_to_object_convert_js_primitive_to_object_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_js_primitive_to_untagged_convert_js_primitive_to_untagged_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_convert_js_primitive_to_untagged_or_deopt_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertUntaggedToJSPrimitiveContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_untagged_to_js_primitive_convert_untagged_to_js_primitive_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceConvertWordToSmiOrDeoptContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_convert_word_to_smi_or_deopt_convert_word_to_smi_or_deopt_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDeadContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_dead_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDebugBreakContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_debug_break_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDebugPrintContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_debug_print_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDeoptimizeContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_deoptimize_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDeoptimizeIfContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_deoptimize_if_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceDoubleArrayMinMaxContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_double_array_min_max_double_array_min_max_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceEnsureWritableFastElementsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_ensure_writable_fast_elements_ensure_writable_fast_elements_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceExternConvertAnyContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_extern_convert_any_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFindOrderedHashEntryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_find_ordered_hash_entry_find_ordered_hash_entry_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFloat64SameValueContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_float64_same_value_float64_same_value_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFloatIsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_float_is_float_is_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFloatUnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_float_unary_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFrameConstantContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_frame_constant_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceFrameStateContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_frame_state_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceGetContinuationPreservedEmbedderDataContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_get_continuation_preserved_embedder_data_get_continuation_preserved_embedder_data_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceGlobalGetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_global_get_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceGlobalSetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_global_set_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceIsNullContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_is_null_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceIsRootConstantContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_is_root_constant_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceJSStackCheckContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_js_stack_check_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, (), EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadDataViewElementContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_data_view_element_load_data_view_element_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadExternalPointerContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_external_pointer_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadFieldByIndexContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_field_by_index_load_field_by_index_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadMessageContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_message_load_message_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadRootRegisterContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_root_register_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, List1ReducerBase, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, List1ReducerBase, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadStackArgumentContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_stack_argument_load_stack_argument_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadStackPointerContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_stack_pointer_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadTrustedPointerContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_trusted_pointer_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceLoadTypedElementContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_load_typed_element_load_typed_element_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMajorGCForCompilerTestingContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_major_gc_for_compiler_testing_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), 0, (), EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMakeTupleContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_make_tuple_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), 0, (), EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMaybeGrowFastElementsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_maybe_grow_fast_elements_maybe_grow_fast_elements_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMemoryBarrierContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_memory_barrier_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMemoryCopyContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_memory_copy_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceMemoryFillContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_memory_fill_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceNewArgumentsElementsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_new_arguments_elements_new_arguments_elements_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceNewArrayContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_new_array_new_array_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceNewConsStringContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_new_cons_string_new_cons_string_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceNullContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_null_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceObjectIsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_object_is_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceObjectIsNumericValueContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_object_is_numeric_value_object_is_numeric_value_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceOsrValueContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_osr_value_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceOverflowCheckedUnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_overflow_checked_unary_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceParameterContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_parameter_parameter_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReducePauseContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_pause_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReducePrepareForLoopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_prepare_for_loop_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceProcessWasmArgumentContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_process_wasm_argument_process_wasm_argument_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceRetainContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_retain_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceReturnContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_return_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceRootConstantContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_root_constant_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceRttCanonContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_rtt_canon_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceRuntimeAbortContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_runtime_abort_runtime_abort_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSameValueContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_same_value_same_value_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSelectContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_select_op_index_3::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSetContinuationPreservedEmbedderDataContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_set_continuation_preserved_embedder_data_set_continuation_preserved_embedder_data_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSetStackPointerContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_set_stack_pointer_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceShiftContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_shift_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128BinopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_binop_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ConstantContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_constant_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ExtractLaneContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_extract_lane_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128LaneMemoryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_lane_memory_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128LoadPairDeinterleaveContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_load_pair_deinterleave_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128LoadTransformContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_load_transform_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128MoveLaneContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_move_lane_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ReduceContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_reduce_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ReplaceLaneContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_replace_lane_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ShiftContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_shift_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128ShuffleContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_shuffle_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128SplatContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_splat_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128TernaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_ternary_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128TestContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_test_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd128UnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd128_unary_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256BinopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_binop_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256ConstantContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_constant_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256Extract128LaneContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_extract128_lane_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256LoadTransformContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_load_transform_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256ShiftContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_shift_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256ShufdContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_shufd_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256ShufpsContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_shufps_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256SplatContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_splat_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256TernaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_ternary_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256UnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_unary_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimd256UnpackContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd256_unpack_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceSimdPack128To256Continuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_simd_pack128_to256_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStackPointerGreaterThanContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_stack_pointer_greater_than_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStackSlotContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_stack_slot_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStaticAssertContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_static_assert_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStoreDataViewElementContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_store_data_view_element_store_data_view_element_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStoreMessageContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_store_message_store_message_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStoreTypedElementContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_store_typed_element_store_typed_element_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringAsWtf16Continuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_as_wtf16_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringAtContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_at_string_at_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringComparisonContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_comparison_string_comparison_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringConcatContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_concat_string_concat_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringFromCodePointAtContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_from_code_point_at_string_from_code_point_at_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringIndexOfContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_index_of_string_index_of_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringLengthContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_length_string_length_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringOrOddballStrictEqualContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_or_oddball_strict_equal_string_or_oddball_strict_equal_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringPrepareForGetCodeUnitContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_prepare_for_get_code_unit_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringSliceContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_slice_string_slice_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStringSubstringContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_string_substring_string_substring_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStructAtomicRMWContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_struct_atomic_rmw_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStructGetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_struct_get_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceStructSetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_struct_set_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTaggedBitcastContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_tagged_bitcast_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTailCallContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_tail_call_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTransitionAndStoreArrayElementContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_transition_and_store_array_element_transition_and_store_array_element_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTransitionElementsKindContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_transition_elements_kind_transition_elements_kind_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTransitionElementsKindOrCheckMapContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_transition_elements_kind_or_check_map_transition_elements_kind_or_check_map_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTrapIfContinuation<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_trap_if_trap_if_op_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTruncateJSPrimitiveToUntaggedContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_truncate_js_primitive_to_untagged_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_truncate_js_primitive_to_word32_or_deopt_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTryChangeContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_try_change_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceTypedArrayLengthContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_typed_array_length_typed_array_length_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceUnreachableContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_unreachable_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmAllocateArrayContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_allocate_array_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmAllocateStructContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_allocate_struct_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmFXArgBufferContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_fx_arg_buffer_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmIncCoverageCounterContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_inc_coverage_counter_wasm_inc_coverage_counter_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmRefFuncContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_ref_func_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmStackCheckContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_stack_check_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmTrapContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_trap_wasm_trap_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmTypeAnnotationContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_type_annotation_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmTypeCastContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_type_cast_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWasmTypeCheckContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_wasm_type_check_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWeakCollectionGetContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_assembler_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_weak_collection_get_weak_collection_get_op::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWord32PairBinopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word32_pair_binop_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWord64Add3Continuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word64_add3_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWord64AddSub128BinopContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word64_add_sub128_binop_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWord64MulWideContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word64_mul_wide_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, 0, GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWordBinopDeoptOnOverflowContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word_binop_deopt_on_overflow_op_index::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl
    ReduceWordUnaryContinuation<
        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_typed_optimizations_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        UniformReducerAdapter::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_input_graph_word_unary_op_index_2::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, 0, ()>((*this).this_ as *mut UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, ig_index, operation)
    }
}

impl<T: Copy> UniformReducerAdapter<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch_op_index_3<U: Copy, V: Copy, W: Copy, const N: u8, X: Copy, Y: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex
    where
        U: ReduceInputGraphOperation<
                BranchOp,
                ReduceBranchContinuation<EmitProjectionReducer<T>>,
                V,
                W,
                (),
                (),
                (),
                (),
                (),
                (),
                X,
                X,
                N,
                (),
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                Y,
                (),
                (),
                (),
            >,
    {
        <U as ReduceInputGraphOperation<
            BranchOp,
            ReduceBranchContinuation<EmitProjectionReducer<T>>,
            V,
            W,
            (),
            (),
            (),
            (),
            (),
            (),
            X,
            X,
            N,
            (),
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            Y,
            (),
            (),
            (),
        >>::reduce_input_graph_operation(this as *mut U, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select_op_index_3<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        const N: u8,
        T2_2: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex
    where
        U: ReduceInputGraphOperation<
                SelectOp,
                ReduceSelectContinuation<EmitProjectionReducer<T>>,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                (),
                T2_2,
                T2_2,
                T2_2,
                N,
                T2,
                Y,
                Z,
                T2,
                T2,
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                Y,
                Z,
                T2,
                T2,
                Y,
                Z,
                T2,
            >,
    {
        <U as ReduceInputGraphOperation<
            SelectOp,
            ReduceSelectContinuation<EmitProjectionReducer<T>>,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            (),
            T2_2,
            T2_2,
            T2_2,
            N,
            T2,
            Y,
            Z,
            T2,
            T2,
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            Y,
            Z,
            T2,
            T2,
            Y,
            Z,
            T2,
        >>::reduce_input_graph_operation(this as *mut U, ig_index, operation)
    }
}

impl
    UniformReducerAdapter<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            List1,
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            BlockInstrumentationReducer,
        >(
            &mut ReduceChangeContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            List1,
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            BlockInstrumentationReducer,
        >(
            &mut ReduceLoadContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            List1,
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            (),
            BlockInstrumentationReducer,
        >(
            &mut ReduceStoreContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            List1,
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            BlockInstrumentationReducer,
            (),
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_store_simplification_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
        >::reduce_input_graph::<
            UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            List1,
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            (),
            (),
            BlockInstrumentationReducer,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            >::new(
                this as *mut LoadStoreSimplificationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl<T: Copy, U: Copy> UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op_3<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceChange<(), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        ReduceChangeContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_op_index::<V>(&mut ReduceChangeContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op_2<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceStore<index::V<None_>, (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        ReduceStoreContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_2::<V>(&mut ReduceStoreContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op_2<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex
    where
        W: assembler::ReduceWordBinop<(), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        ReduceWordBinopContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_op_index::<V, W>(&mut ReduceWordBinopContinuation_2::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<(), (), ()>,
    {
        ReduceCatchBlockBeginContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_2::<V>(&mut ReduceCatchBlockBeginContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2, (), (), ()>,
    {
        ReduceLoadContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph_op_index::<V, W, X, Y, Z, (), T2, (), ()>(&mut ReduceLoadContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_op_index_4<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceChange<(), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        Self::reduce_input_graph_operation_change_op_3::<V>(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_6<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: assembler::ReduceStore<index::V<None_>, (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        Self::reduce_input_graph_operation_store_op_2::<V>(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_op_index<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex
    where
        W: assembler::ReduceWordBinop<(), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        Self::reduce_input_graph_operation_word_binop_op_2::<V, W>(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_2<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<(), (), ()>,
    {
        Self::reduce_input_graph_operation_catch_block_begin_op::<V>(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_op_index_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2, (), (), ()>,
    {
        Self::reduce_input_graph_operation_load_op_3::<V, W, X, Y, Z, T2>(this, ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                        List1ReducerBase,
                    >,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            (),
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            (),
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            (),
        >(
            &mut ReduceWord64Add3Continuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    List1ReducerBase,
                >,
            >,
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_op_index(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>,
            TypedOptimizationsReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerTypedOptimizationsReducer, List1ReducerBase>>>,
            TypedOptimizationsReducer,
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceTypedOptimizationsReducer>::new(
                this as *mut AssemblerOpInterfaceTypedOptimizationsReducer,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>>, WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>>>, WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, (), ()>(&mut ReduceGotoContinuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>>, WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, (), (), (), (), (), (), (), (), ()>(&mut ReduceParameterContinuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>,
            >,
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            (),
            (),
            (),
            GraphEmitter<
                StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>,
            >,
            (),
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>,
            >,
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            (),
            (),
            (),
            GraphEmitter<
                StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>,
            >,
            (),
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            >::new(
                this as *mut AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>>, WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, List1ReducerBase>>, ()>(&mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer), ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), (), ()>(&mut ReduceChangeContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>,
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>,
            >,
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(
                this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>,
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(
                this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), (), (), (), (), (), ()>(&mut ReduceParameterContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, ()>(&mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, ()>(&mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>,
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(
                this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, ()>(&mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), ()>(&mut ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_emitter_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>, (), (), (), (), (), (), (), (), (), (), ()>(&mut ReduceWordBinopContinuation::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::new(this as *mut AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer), ig_index, operation)
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceWasmRevecReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_op_index(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceWasmRevecReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmRevecReducer, List1GraphEmitter>>,
            WasmRevecReducer,
            WasmRevecReducer,
            (),
            EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceWasmRevecReducer>::new(
                this as *mut AssemblerOpInterfaceWasmRevecReducer,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceWasmShuffleReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            WasmShuffleReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>>,
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::new(
                this as *mut AssemblerOpInterfaceWasmShuffleReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::new(
                this as *mut AssemblerOpInterfaceWasmShuffleReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            (),
        >(
            &mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::new(
                this as *mut AssemblerOpInterfaceWasmShuffleReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            (),
        >(
            &mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceWasmShuffleReducer>::new(
                this as *mut AssemblerOpInterfaceWasmShuffleReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmShuffleReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmShuffleReducer>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerWasmShuffleReducer, List1GraphEmitter>>,
            (),
        >(
            &mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceWasmShuffleReducer>::new(
                this as *mut AssemblerOpInterfaceWasmShuffleReducer,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorGraphVisitor> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorGraphVisitor,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorGraphVisitor,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            (),
        >(
            &mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorGraphVisitor,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            (),
        >(
            &mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorGraphVisitor,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op_emit_projection_reducer(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerGraphVisitor, List1_3>>,
            (),
        >(
            &mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceGraphVisitorGraphVisitor>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorGraphVisitor,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorReschedulingReducer> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            (),
            (),
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>, ()>(&mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::new(this as *mut AssemblerOpInterfaceGraphVisitorReschedulingReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, AssemblerOpInterfaceGraphVisitorReschedulingReducer, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, (), (), (), GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>, ()>(&mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::new(this as *mut AssemblerOpInterfaceGraphVisitorReschedulingReducer), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            (),
            (),
            (),
            GraphEmitter<StackBottom<AssemblerGraphVisitor_2, List1GraphEmitter>>,
            (),
        >(
            &mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceGraphVisitorReschedulingReducer>::new(
                this as *mut AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>, BlockInstrumentationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>, BlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, (), ()>(&mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>), ig_index, operation)
    }
}

impl<T: Copy, U: Copy>
    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op_op_index_2<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        MemoryOptimizationReducer<W>:
            ReduceMajorGcForCompilerTesting<index::V<None_>, (), (), (), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        ReduceMajorGCForCompilerTestingContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_3::<V, W>(
            &mut ReduceMajorGCForCompilerTestingContinuation::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_op_index_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        T: InputGraph + OutputGraph + Get,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<V, W, X, Y, Z>(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op_op_index_2<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        W: assembler::ReduceChangeOrDeopt,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        ReduceChangeOrDeoptContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_3::<V, W>(
            &mut ReduceChangeOrDeoptContinuation::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_op_index_2<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        MemoryOptimizationReducer<W>:
            ReduceMajorGcForCompilerTesting<index::V<None_>, (), (), (), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        Self::reduce_input_graph_operation_major_gc_for_compiler_testing_op_op_index_2::<V, W>(
            this, ig_index, operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto_op_index<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex
    where
        T: InputGraph + OutputGraph + Get,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        Self::reduce_input_graph_operation_goto_op_op_index_2::<V, W, X, Y, Z>(this, ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_op_index_2<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        W: assembler::ReduceChangeOrDeopt,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        Self::reduce_input_graph_operation_change_or_deopt_op_op_index_2::<V, W>(this, ig_index, operation)
    }
}

impl
    UniformReducerAdapter<
        ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_op_index(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_catch_block_begin_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        ReduceCatchBlockBeginContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, Object, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, (), IfElseCascadeToSwitchReducer, (), ()>(&mut ReduceCatchBlockBeginContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), (), ()>(&mut ReduceChangeContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, AssemblerIfElseCascadeToSwitchReducer>(&mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>, (), (), ()>(&mut ReduceLoadContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, (), (), (), (), ()>(&mut ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>(&mut ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>(&mut ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), (), ()>(&mut ReduceStoreContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>(&mut ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>>(&mut ReduceWord64AddSub128BinopContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_escape_analysis_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, IfElseCascadeToSwitchReducer, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>, (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), (), (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), (), (), (), ()>(&mut ReduceWordBinopContinuation::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>), ig_index, operation)
    }
}

impl
    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_graph_visitor_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
            (),
            (),
            List1GraphVisitor,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            (),
            (),
            (),
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }
}

impl
    UniformReducerAdapter<
        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>,
            LoopOptimizationReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>,
            LoopOptimizationReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>,
            AssemblerLoopOptimizationReducer,
        >(
            &mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, LoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, (), (), (), (), ()>(&mut ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, LoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>(&mut ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, LoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>(&mut ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, LoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>, AssemblerLoopOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>>(&mut ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>), ig_index, operation)
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, LoopPeelingReducerStackBottom, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, LoopPeelingReducerStackBottom, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, AssemblerLoopPeelingReducerMachineOptimizationReducer>(&mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, LoopPeelingReducerStackBottom, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>>, (), (), ()>(&mut ReduceLoadContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, LoopPeelingReducerStackBottom, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, (), (), ()>(&mut ReduceStoreContinuation::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            LoopPeelingReducerStackBottom,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            (),
            (),
            (),
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            ),
            ig_index,
            operation,
        )
    }
}

impl
    UniformReducerAdapter<
        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_catch_block_begin_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        ReduceCatchBlockBeginContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            Object,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            (),
            LoopStackCheckElisionReducerReducerBase,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            List1_2,
        >(
            &mut ReduceCatchBlockBeginContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_late_load_elimination_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            LoopStackCheckElisionReducerReducerBase,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                    >,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl
    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_machine_optimization_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl
    UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                BranchEliminationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            (),
            (),
            (),
            (),
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl
    UniformReducerAdapter<
        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            List1,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::new(
                this as *mut ValueNumberingReducer<
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                >,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
        >(
            &mut ReduceGotoContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_reducer_base_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op_op_index(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, MaglevAssertTypesReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(&mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>), ig_index, operation)
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph::<
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            WasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            WasmInJSInliningReducer,
            AssemblerWasmInJSInliningReducer,
        >(
            &mut ReduceGotoContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, (), (), (), (), ()>(&mut ReduceParameterContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, AssemblerWasmInJSInliningReducer, WasmInJSInliningReducer>(&mut ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, AssemblerWasmInJSInliningReducer, WasmInJSInliningReducer>(&mut ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>), ig_index, operation)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, AssemblerWasmInJSInliningReducer, WasmInJSInliningReducer>(&mut ReduceWord64Add3Continuation::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::new(this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>), ig_index, operation)
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        ReduceChangeContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceChangeContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        ReduceLoadContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >,
            (),
            (),
            (),
        >(
            &mut ReduceLoadContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceParameterContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            &mut ReduceSimd128LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            &mut ReduceSimd256LoadTransformContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            (),
            (),
            (),
            (),
        >(
            &mut ReduceStoreContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        ReduceWord64Add3Continuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            &mut ReduceWord64Add3Continuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            &mut ReduceWord64AddSub128BinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_lowering_reducer_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        ReduceWordBinopContinuation::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_input_graph::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            &mut ReduceWordBinopContinuation::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::new(
                this as *mut ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            ig_index,
            operation,
        )
    }
}

impl UniformReducerAdapter<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation_value_numbering_reducer_op_index_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        ReduceGotoContinuation::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>::reduce_input_graph_typed_optimizations_reducer::<AssemblerOpInterfaceAssertTypesReducer, AssertTypesReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>(&mut ReduceGotoContinuation::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>::new(this as *mut ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>), ig_index, operation)
    }
}

rt::forward!(UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer> as ReduceInputGraphOperationWithOperationGotoOp<ReduceGotoContinuation<AssemblerOpInterfaceTypedOptimizationsReducer>>: reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex = UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_input_graph_operation_goto_op_op_index);

rt::forward!(UniformReducerAdapter<AssemblerOpInterfaceWasmRevecReducer> as ReduceInputGraphOperationWithOperationGotoOp<ReduceGotoContinuation<AssemblerOpInterfaceWasmRevecReducer>>: reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex = UniformReducerAdapter::<AssemblerOpInterfaceWasmRevecReducer>::reduce_input_graph_operation_goto_op_op_index);

rt::forward!(UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>> as ReduceInputGraphOperationWithOperationGotoOp<ReduceGotoContinuation<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>: reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex = UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>::reduce_input_graph_operation_goto_op_op_index);

rt::forward!(UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>> as ReduceInputGraphOperationWithOperationGotoOp<ReduceGotoContinuation<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>: reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex = UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_operation_goto_op_op_index);

pub trait ReduceFrameState<T, U, V, W, X, Y, Z, T2, T2_2>: Sized {
    unsafe fn reduce_frame_state(this: *mut Self, args: T, args_2: bool, args_3: *const FrameStateData) -> OpIndex;
}

pub trait ReduceLoadWithArgs<T, U, V, W, X, Y, Z, T2>: Sized {
    unsafe fn reduce_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex;
}

pub trait ReduceTaggedBitcast<T, U, V, W, X, Y, Z, T2, T2_2>: Sized {
    unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        args: T,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex;
}

pub trait ReduceInputGraphGoto<T, U, V, W, X, Y>: Sized {
    unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: OpIndex, op: *const GotoOp) -> OpIndex;
}

pub trait ReduceSimd128LoadTransform<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn reduce_simd128_load_transform(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex;
}

pub trait ReduceSimd128MoveLane<T, U, V, W, X, Y, Z, T2>: Sized {
    unsafe fn reduce_simd128_move_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex;
}

pub trait ReduceSimd256LoadTransform<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn reduce_simd256_load_transform(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex;
}

pub trait ReduceWord64Add3<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn reduce_word64_add3(this: *mut Self, args: Args0, args_2: Args0, args_3: Args0) -> OpIndex;
}

pub trait ReduceWord64AddSub128Binop<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex;
}

pub trait ReduceInputGraphWordBinop_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>: Sized {
    unsafe fn reduce_input_graph_word_binop(this: *mut Self, ig_index: OpIndex, op: *const WordBinopOp) -> OpIndex;
}

pub trait ReduceGoto<T, U, V, W>: Sized {
    unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> index::V<None_>;
}

pub trait ReduceInputGraphOperation<
    Op,
    Continuation,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    T2,
    T2_2,
    T2_3,
    const N: u8,
    T2_4,
    T2_5,
    T2_6,
    T2_7,
    T2_8,
    T2_9,
    T2_10,
    T2_11,
    T2_12,
    T2_13,
    T2_14,
    T2_15,
    T2_16,
    T2_17,
    T2_18,
    T2_19,
    T2_20,
    T2_21,
>: Sized
{
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex;
}

rt::forward!(UniformReducerAdapter<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto_2::<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, (), AssemblerAssertTypesReducer>);

impl<T: Copy, U: Copy, V: Copy> ReduceGoto_2<U, V> for UniformReducerAdapter<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<GotoOp>,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter::<StackCheckLoweringReducer<T>>::reduce_goto_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            GraphEmitter<StackBottom<U, V>>,
            U,
        >(this, args, args_2)
    }
}

rt::forward!(UniformReducerAdapter<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto_2::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>);

rt::forward!(UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto_2::<AssemblerOpInterfaceWasmRevecReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, (), ()>);

impl<Args0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceFrameState<Args0, T, U, V, W, X, Y, Z, T2> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith3ArgsOpIndexVectorVector<Args0, ReduceFrameStateContinuation<Next>, U, V, X, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn reduce_frame_state(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_frame_state::<Args0, T, U, V, W, X, Y, Z, T2>(this, args, args_2, args_3)
    }
}

rt::forward!(UniformReducerAdapter<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto::<BlockInstrumentationReducer, (), ()>);

impl<T: Copy> ReduceGoto_2<(), ()>
    for UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>>:
        assembler::Asm<T> + WrapInTupleIfNeeded<GotoOp>,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>>::reduce_goto::<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>>, (), ()>(this, args, args_2)
    }
}

impl<T: Copy> ReduceGoto_2<(), ()>
    for UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>>
where
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>>:
        assembler::Asm<T> + WrapInTupleIfNeeded<GotoOp>,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>>::reduce_goto::<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>>, (), ()>(this, args, args_2)
    }
}

rt::forward!(UniformReducerAdapter<AssemblerOpInterfaceGraphVisitorGraphVisitor> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, (), ()>);

impl<T: Copy, U: Copy> ReduceGoto_2<U, ()>
    for UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>
where
    U: ReduceOperationWith2ArgsBlock<
            ReduceGotoContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>::reduce_goto::<
            U,
            (),
            (),
        >(this, args, args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceGoto_2<U, V> for UniformReducerAdapter<ValueNumberingReducer<T>>
where
    ValueNumberingReducer<T>: ReduceGotoWithArgs<U>,
    V: OutputGraph,
    EmitProjectionReducer<ValueNumberingReducer<T>>: assembler::Asm<V> + WrapInTupleIfNeeded<GotoOp>,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter::<ValueNumberingReducer<T>>::reduce_goto::<
            EmitProjectionReducer<ValueNumberingReducer<T>>,
            U,
            V,
        >(this, args, args_2)
    }
}

rt::forward!(UniformReducerAdapterExplicitTruncationReducer as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto::<ExplicitTruncationReducer, (), ()>);

rt::forward!(UniformReducerAdapter<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceGoto_2<(), ()>: reduce_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = Self::reduce_goto::<TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>);

rt::forward!(ReduceGotoContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>> as ReduceInputGraph<GotoOp, (), (), (), (), (), (), (), (), (), (), (), ()>: reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex = Self::reduce_input_graph::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, (), (), (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ReduceInputGraph<GotoOp, V, W, X, Y, (), (), (), (), (), (), (), ()>
    for ReduceGotoContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: InputGraph + Get + OutputGraph,
    W: FixLoopPhi<X>,
    UniformReducerAdapter<Y>: ReduceGoto_2<(), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex {
        ReduceGotoContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph::<
            GraphEmitter<StackBottom<T, U>>,
            V,
            W,
            X,
            Y,
            (),
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ReduceInputGraph<GotoOp, V, W, X, Y, (), (), (), (), (), (), (), ()>
    for ReduceGotoContinuation<
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    T: InputGraph + OutputGraph + Get,
    UniformReducerAdapter<W>: ReduceGoto_2<X, Y>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex {
        ReduceGotoContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<T, U>>,
            V,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            V,
            W,
            X,
            Y,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy> ReduceInputGraph<GotoOp, (), (), (), (), (), (), (), (), (), (), (), ()>
    for ReduceGotoContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
        ReduceInputGraphOperationWithOperationGotoOp<
            ReduceGotoContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex {
        ReduceGotoContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph::<
            UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            (),
            (),
            (),
            (),
            (),
            (),
        >(this, ig_index, operation)
    }
}

impl<Next: Copy> ReduceInputGraphGoto<(), (), (), (), (), ()> for UniformReducerAdapter<Next>
where
    Self: ReduceInputGraphOperationWithOperationGotoOp<ReduceGotoContinuation<Next>>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: OpIndex, operation: *const GotoOp) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_input_graph_goto(this, ig_index, operation)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceLoadWithArgs<T, U, V, W, X, Y, Z, T2> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith7Args<ReduceLoadContinuation<Next>, U, V, X, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_load::<T, U, V, W, X, Y, Z, T2>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceMajorGcForCompilerTesting<OpIndex, T, U, V, W, X, Y, Z, T2, T2_2> for UniformReducerAdapter<Next>
where
    T: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Next>, U, Z, T2, X, Y, T2_2>,
{
    #[inline(always)]
    unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_major_gc_for_compiler_testing::<T, U, V, W, X, Y, Z, T2, T2_2>(this)
    }
}

impl<
    Args0: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
> ReduceSimd128LoadTransform<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
            Args0,
            ReduceSimd128LoadTransformContinuation<Next>,
            X,
            V,
            Y,
            T2_3,
            T2,
            T2_2,
        >,
{
    #[inline(always)]
    unsafe fn reduce_simd128_load_transform(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_simd128_load_transform::<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceSimd128MoveLane<T, U, V, W, X, Y, Z, T2> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
            ReduceSimd128MoveLaneContinuation<Next>,
            U,
            V,
            X,
            Y,
            Z,
            T2,
        >,
{
    #[inline(always)]
    unsafe fn reduce_simd128_move_lane(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_simd128_move_lane::<T, U, V, W, X, Y, Z, T2>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<
    Args0: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
> ReduceSimd256LoadTransform<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
            Args0,
            ReduceSimd256LoadTransformContinuation<Next>,
            X,
            V,
            Y,
            T2_3,
            T2,
            T2_2,
        >,
{
    #[inline(always)]
    unsafe fn reduce_simd256_load_transform(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_simd256_load_transform::<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

rt::forward!(ReduceStoreContinuation<LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>> as ReduceInputGraph<StoreOp, (), (), (), (), (), (), (), (), (), (), (), ()>: reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const StoreOp) -> OpIndex = Self::reduce_input_graph::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>, AssemblerBlockInstrumentationReducer, List1, BlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, (), BlockInstrumentationReducer>);

rt::forward!(ReduceStoreContinuation<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> as ReduceInputGraph<StoreOp, (), (), (), (), (), (), (), (), (), (), (), ()>: reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const StoreOp) -> OpIndex = Self::reduce_input_graph::<StoreStoreEliminationReducer<WasmJSLoweringReducer>, (), (), (), (), (), ()>);

rt::forward!(ReduceStoreContinuation<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer> as ReduceInputGraph<StoreOp, (), (), (), (), (), (), (), (), (), (), (), ()>: reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const StoreOp) -> OpIndex = Self::reduce_input_graph::<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>>, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceInputGraph<StoreOp, V, W, X, Y, Z, (), (), (), (), (), (), ()>
    for ReduceStoreContinuation<
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    MachineOptimizationReducer<W>: assembler::ReduceStore<index::V<None_>, X, Y, Z>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const StoreOp) -> OpIndex {
        ReduceStoreContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph::<GraphEmitter<StackBottom<T, U>>, V, W, X, Y, Z, Z>(this, ig_index, operation)
    }
}

impl<Args0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceTaggedBitcast<Args0, T, U, V, W, X, Y, Z, T2> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith4Args<Args0, ReduceTaggedBitcastContinuation<Next>, U, V, X, Y, Z, T2>,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_tagged_bitcast::<Args0, T, U, V, W, X, Y, Z, T2>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<
    Args0: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
> ReduceWord64Add3<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith3ArgsOpIndex<Args0, ReduceWord64Add3Continuation<Next>, X, V, Y, T2_3, T2, T2_2>,
{
    #[inline(always)]
    unsafe fn reduce_word64_add3(this: *mut Self, args: Args0, args_2: Args0, args_3: Args0) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_word64_add3::<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, args, args_2, args_3,
        )
    }
}

impl<
    Args0: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
> ReduceWord64AddSub128Binop<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for UniformReducerAdapter<Next>
where
    T: ReduceOperationWith5ArgsOpIndex<Args0, ReduceWord64AddSub128BinopContinuation<Next>, X, V, Y, T2_3, T2, T2_2>,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_word64_add_sub128_binop::<Args0, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<FrameStateOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceFrameStateContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<FrameStateOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const FrameStateOp) -> OpIndex {
        ReduceFrameStateContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<FrameStateOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceFrameStateContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith3ArgsOpIndexVectorVector<
            Vector<OpIndex>,
            ReduceFrameStateContinuation<X>,
            Y,
            Z,
            T2,
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const FrameStateOp) -> OpIndex {
        ReduceFrameStateContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<GetContinuationPreservedEmbedderDataOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceGetContinuationPreservedEmbedderDataContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<GetContinuationPreservedEmbedderDataOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        ReduceGetContinuationPreservedEmbedderDataContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_get_continuation_preserved_embedder_data_op_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>, U, GraphEmitter<StackBottom<U, V>>, ReducerBase<GraphEmitter<StackBottom<U, V>>>, GraphEmitter<StackBottom<U, V>>, ReducerBase<GraphEmitter<StackBottom<U, V>>>>(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<GetContinuationPreservedEmbedderDataOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceGetContinuationPreservedEmbedderDataContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<X>, Y, Z, T2, (), (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        ReduceGetContinuationPreservedEmbedderDataContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_get_continuation_preserved_embedder_data_op_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            (),
            (),
            Z,
            T2,
        >(this, ig_index, operation)
    }
}

impl<
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
> ReduceInputGraph<LoadRootRegisterOp, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>
    for ReduceLoadRootRegisterContinuation<Next>
where
    Z: ReduceOperation<ReduceLoadRootRegisterContinuation<Y>, T2, T2_4, T2_5, T2_2, (), ()>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const LoadRootRegisterOp) -> OpIndex {
        ReduceLoadRootRegisterContinuation::<Next>::reduce_input_graph_op_index_2::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<MajorGCForCompilerTestingOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceMajorGCForCompilerTestingContinuation<StackCheckLoweringReducer<T>>
where
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<MajorGCForCompilerTestingOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceMajorGCForCompilerTestingContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    W: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<X>, Y, Z, T2, (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            (),
            (),
            Z,
            T2,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<MakeTupleOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceMakeTupleContinuation<StackCheckLoweringReducer<T>>
where
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<MakeTupleOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const MakeTupleOp) -> OpIndex {
        ReduceMakeTupleContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<MakeTupleOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceMakeTupleContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    W: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<X>, Y, Z, T2, (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const MakeTupleOp) -> OpIndex {
        ReduceMakeTupleContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            (),
            (),
            Z,
            T2,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<ParameterOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceParameterContinuation<StackCheckLoweringReducer<T>>
where
    U: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<ParameterOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const ParameterOp) -> OpIndex {
        ReduceParameterContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph::<
            UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceInputGraph<ParameterOp, V, (), (), (), (), (), (), (), (), (), (), ()>
    for ReduceParameterContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
        assembler::Asm<T> + WrapInTupleIfNeeded<ParameterOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const ParameterOp) -> OpIndex {
        ReduceParameterContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_input_graph::<GraphEmitter<StackBottom<T, U>>, V, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>, (), (), (), (), (), (), (), (), ()>(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<ParameterOp, V, W, (), (), (), (), (), (), (), (), (), ()>
    for ReduceParameterContinuation<
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    W: GetSourcePositionFor,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        assembler::Asm<T> + WrapInTupleIfNeeded<ParameterOp>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const ParameterOp) -> OpIndex {
        ReduceParameterContinuation::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph::<
            GraphEmitter<StackBottom<T, U>>,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            W,
            (),
            (),
            (),
            (),
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<ParameterOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceParameterContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    T: GeneratingUnreachableOperations,
    W: ReduceOperationWith3ArgsI32RegisterRepresentation<ReduceParameterContinuation<X>, Y, Z, T2, (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const ParameterOp) -> OpIndex {
        ReduceParameterContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph::<
            UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            (),
            (),
            Z,
            T2,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<RttCanonOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceRttCanonContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<RttCanonOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const RttCanonOp) -> OpIndex {
        ReduceRttCanonContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<RttCanonOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceRttCanonContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<X>, Y, Z, T2, (), (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const RttCanonOp) -> OpIndex {
        ReduceRttCanonContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<Simd128LoadTransformOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceSimd128LoadTransformContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<Simd128LoadTransformOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraph<Simd128LoadTransformOp, V, W, X, Y, Z, T2, T2_2, T2_3, (), (), (), ()>
    for ReduceSimd128LoadTransformContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
            OpIndex,
            ReduceSimd128LoadTransformContinuation<X>,
            T2,
            Z,
            T2_2,
            T2_3,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd128LoadTransformContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            T2_2,
            (),
            T2_3,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<Simd128MoveLaneOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceSimd128MoveLaneContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<Simd128MoveLaneOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const Simd128MoveLaneOp) -> OpIndex {
        ReduceSimd128MoveLaneContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<Simd128MoveLaneOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceSimd128MoveLaneContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
            ReduceSimd128MoveLaneContinuation<X>,
            Y,
            Z,
            T2,
            (),
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const Simd128MoveLaneOp) -> OpIndex {
        ReduceSimd128MoveLaneContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<Simd256LoadTransformOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceSimd256LoadTransformContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<Simd256LoadTransformOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraph<Simd256LoadTransformOp, V, W, X, Y, Z, T2, T2_2, T2_3, (), (), (), ()>
    for ReduceSimd256LoadTransformContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
            OpIndex,
            ReduceSimd256LoadTransformContinuation<X>,
            T2,
            Z,
            T2_2,
            T2_3,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        ReduceSimd256LoadTransformContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            T2_2,
            (),
            T2_3,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<TaggedBitcastOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceTaggedBitcastContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<TaggedBitcastOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const TaggedBitcastOp) -> OpIndex {
        ReduceTaggedBitcastContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<TaggedBitcastOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceTaggedBitcastContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<X>, Y, Z, T2, (), (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const TaggedBitcastOp) -> OpIndex {
        ReduceTaggedBitcastContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            (),
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceInputGraph<Word64Add3Op, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceWord64Add3Continuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<Word64Add3Op>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const Word64Add3Op) -> OpIndex {
        ReduceWord64Add3Continuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraph<Word64Add3Op, V, W, X, Y, Z, T2, T2_2, T2_3, (), (), (), ()>
    for ReduceWord64Add3Continuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<X>, T2, Z, T2_2, T2_3, (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const Word64Add3Op) -> OpIndex {
        ReduceWord64Add3Continuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            T2_2,
            (),
            T2_3,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceInputGraph<Word64AddSub128BinopOp, U, V, W, (), (), (), (), (), (), (), (), ()>
    for ReduceWord64AddSub128BinopContinuation<StackCheckLoweringReducer<T>>
where
    U: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + PhaseZone + CurrentBlock,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        assembler::Asm<U> + WrapInTupleIfNeeded<Word64AddSub128BinopOp>,
    OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: operations::Map + Assembler<U>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<StackCheckLoweringReducer<T>>::reduce_input_graph_op_index_2::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
            StackCheckLoweringReducer<T>,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            U,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
        >(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraph<Word64AddSub128BinopOp, V, W, X, Y, Z, T2, T2_2, T2_3, (), (), (), ()>
    for ReduceWord64AddSub128BinopContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    W: ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<X>, T2, Z, T2_2, T2_3, (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        ReduceWord64AddSub128BinopContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index_2::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            T,
            U,
            V,
            W,
            X,
            W,
            Y,
            Z,
            (),
            T2,
            T2_2,
            (),
            T2_3,
        >(this, ig_index, operation)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraphWord64AddSub128Binop_2<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for UniformReducerAdapter<Next>
where
    X: ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<W>, T2_2, Z, T2, T2_3, (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word64_add_sub128_binop(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_input_graph_word64_add_sub128_binop_op_index::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(this, ig_index, operation)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphLoad_2<T, U, V, W, X, Y, Z, T2, T2_2> for UniformReducerAdapter<Next>
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    X: ReduceOperationWith7Args<ReduceLoadContinuation<W>, Y, Z, T2, T2_2, (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_load(this: *mut Self, ig_index: OpIndex, operation: *const LoadOp) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_input_graph_load_op_index::<T, U, V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, operation,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceInputGraphWordBinop_2<T, U, V, W, X, Y, Z, (), (), (), (), ()> for UniformReducerAdapter<Next>
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    X: ReduceOperationWith4ArgsWordWordBinopOpKind<OpIndex, ReduceWordBinopContinuation<W>, Y, Z>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word_binop(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        UniformReducerAdapter::<Next>::reduce_input_graph_word_binop_2::<T, U, V, W, X, Y, Z>(this, ig_index, operation)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraph<LoadOp, V, W, X, Y, Z, T2, (), (), (), (), (), ()>
    for ReduceLoadContinuation<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2, (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const LoadOp) -> OpIndex {
        ReduceLoadContinuation::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::reduce_input_graph_op_index::<V, W, X, Y, Z, T2>(this, ig_index, operation)
    }
}
