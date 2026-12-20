// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operations.cc, src/compiler/turboshaft/operations.h
// What libv8.so has in another form than src/compiler/turboshaft/operations.rs, or alone.

use super::*;

impl<Derived: Copy> FixedArityOperationT<1, Derived> {
    #[inline(always)]
    pub unsafe fn explode_impl<
        Fn_: Copy,
        Mapper: Copy,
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
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> T
    where
        Derived: Options<U>,
        Fn_: CallWith2Args<V, T, W, X, Y, Z, T2, T2_2, T2_3>,
        Mapper: Map,
        Self: InputCount,
        *mut U: Get<V>,
    {
        let mut options =
            <Derived as Options<U>>::options(OperationT::<Derived>::derived_this(this as *const OperationT<Derived>));
        <Fn_ as CallWith2Args<V, T, W, X, Y, Z, T2, T2_2, T2_3>>::call(
            &raw const fn_,
            <Mapper as Map>::map(
                mapper,
                OperationT::<Derived>::input_usize_2(this as *const OperationT<Derived>, 0).base,
            ),
            *<*mut U as Get<V>>::get(&raw mut options),
        )
    }
}

impl<Derived: Copy> FixedArityOperationT<2, Derived> {
    #[inline(always)]
    pub unsafe fn explode_impl_2_3<
        Fn_: Copy,
        Mapper: Copy,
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
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> T
    where
        Derived: Options<tuple<U, V, W>>,
        Fn_: CallWith5Args<U, V, W, T, X, T2_5, T2_6, T2_7, T2_8, T2_3, T2_4>,
        Mapper: Map,
        Self: InputCount,
    {
        let mut options = <Derived as Options<tuple<U, V, W>>>::options(OperationT::<Derived>::derived_this(
            this as *const OperationT<Derived>,
        ));
        <Fn_ as CallWith5Args<U, V, W, T, X, T2_5, T2_6, T2_7, T2_8, T2_3, T2_4>>::call(
            &raw const fn_,
            <Mapper as Map>::map(mapper, OperationT::<Derived>::input(this as *const OperationT<Derived>, 0).base),
            <Mapper as Map>::map(mapper, OperationT::<Derived>::input(this as *const OperationT<Derived>, 1).base),
            *get_mut_0::<U, V, W>(&raw mut options),
            *get_mut_1::<U, V, W>(&raw mut options),
            *get_mut_2_2::<U, V, W>(&raw mut options),
        )
    }
}

impl<const INPUT_COUNT: usize, Derived: Copy> FixedArityOperationT<INPUT_COUNT, Derived> {
    #[inline(always)]
    pub unsafe fn explode_2<
        Fn_: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        Mapper: Copy,
        const N: usize,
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
    >(
        this: *const Self,
        fn_: Fn_,
        mapper: T,
    ) -> U
    where
        Self: ExplodeImplAssembleOutputGraphAssumeMapClosure<
                Fn_,
                T,
                V,
                W,
                U,
                Mapper,
                N,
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
                T2_9,
            >,
    {
        <Self as ExplodeImplAssembleOutputGraphAssumeMapClosure<
            Fn_,
            T,
            V,
            W,
            U,
            Mapper,
            N,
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
            T2_9,
        >>::explode_impl(this, fn_, mapper, rt::zeroed::<V>(), rt::zeroed::<W>())
    }

    #[inline(always)]
    pub unsafe fn explode_4<
        Fn_: Copy,
        Mapper: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
        const K: usize,
        const L: usize,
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
    >(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
    ) -> T
    where
        Self: ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
                Fn_,
                Mapper,
                U,
                V,
                T,
                N,
                M,
                K,
                L,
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
                T2_9,
                T2_10,
            >,
    {
        <Self as ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
            Fn_,
            Mapper,
            U,
            V,
            T,
            N,
            M,
            K,
            L,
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
            T2_9,
            T2_10,
        >>::explode_impl(this, fn_, mapper, rt::zeroed::<U>(), rt::zeroed::<V>())
    }
}

impl FixedArityOperationT<0, MajorGCForCompilerTestingOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_usize_assemble_output_graph_major_gc_for_compiler_testing_closure_3<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex
    where
        X: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<W>, Y, T2_4, T2_5, T2_2, T2_3, T2_6>,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_26::<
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
        >(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_impl_usize_assemble_output_graph_major_gc_for_compiler_testing_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_0<usize>,
    ) -> V
    where
        W: ReduceMajorGcForCompilerTesting<V, X, Y, Z, T2, T2_2, (), Z, T2, ()>,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_7::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(&raw const fn_)
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_major_gc_for_compiler_testing_closure_3<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<W>, Y, T2_4, T2_5, T2_2, T2_3, T2_6>,
    {
        Self::explode_impl_usize_assemble_output_graph_major_gc_for_compiler_testing_closure_3::<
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
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_0<usize>), rt::zeroed!(integer_sequence_0<usize>))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_major_gc_for_compiler_testing_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> V
    where
        W: ReduceMajorGcForCompilerTesting<V, X, Y, Z, T2, T2_2, (), Z, T2, ()>,
    {
        Self::explode_impl_usize_assemble_output_graph_major_gc_for_compiler_testing_closure::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_0<usize>), rt::zeroed!(integer_sequence_0<usize>))
    }
}

impl FixedArityOperationT<1, RttCanonOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_rtt_canon_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> OpIndex
    where
        X: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<W>, Y, Z, T2_2, T2_3, T2_4, T2_5>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options =
            RttCanonOp::options(OperationT::<RttCanonOp>::derived_this(this as *const OperationT<RttCanonOp>));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_2_args_module_type_index_3::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<RttCanonOp>::input_usize_2(this as *const OperationT<RttCanonOp>, 0).base), *get_mut_module_type_index(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_rtt_canon_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<W>, Y, Z, T2_2, T2_3, T2_4, T2_5>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_rtt_canon_closure_2::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_1),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl FixedArityOperationT<1, TaggedBitcastOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_tagged_bitcast_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_1,
        p4: integer_sequence<usize>,
    ) -> OpIndex
    where
        X: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<W>, Y, Z, T2_2, T2_3, T2_4, T2_5>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = TaggedBitcastOp::options(OperationT::<TaggedBitcastOp>::derived_this(
            this as *const OperationT<TaggedBitcastOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_4_args_tagged_bitcast_op_kind_4::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<TaggedBitcastOp>::input_usize_2(this as *const OperationT<TaggedBitcastOp>, 0).base), *get_mut_0::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_1::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options), *get_mut_2_2::<RegisterRepresentation, RegisterRepresentation, TaggedBitcastOpKind>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_tagged_bitcast_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<W>, Y, Z, T2_2, T2_3, T2_4, T2_5>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_tagged_bitcast_closure_2::<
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
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_1), rt::zeroed!(integer_sequence<usize>))
    }
}

impl FixedArityOperationT<2, Simd128LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_simd128_load_transform_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = Simd128LoadTransformOp::options(OperationT::<Simd128LoadTransformOp>::derived_this(
            this as *const OperationT<Simd128LoadTransformOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_5_args_transform_kind_5::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Simd128LoadTransformOp>::input(this as *const OperationT<Simd128LoadTransformOp>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Simd128LoadTransformOp>::input(this as *const OperationT<Simd128LoadTransformOp>, 1).base), *get_mut_0::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_1::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_2_2::<LoadOpKind, Simd128LoadTransformOpTransformKind, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_simd128_load_transform_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_simd128_load_transform_closure_2::<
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
            T2_7,
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_2<usize>), rt::zeroed!(integer_sequence<usize>))
    }
}

impl FixedArityOperationT<2, Simd128MoveLaneOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_simd128_move_lane_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<W>,
                Y,
                Z,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = Simd128MoveLaneOp::options(OperationT::<Simd128MoveLaneOp>::derived_this(
            this as *const OperationT<Simd128MoveLaneOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_5_args_u8_3::<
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
        >(
            &raw const fn_,
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(
                mapper,
                OperationT::<Simd128MoveLaneOp>::input(this as *const OperationT<Simd128MoveLaneOp>, 0).base,
            ),
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(
                mapper,
                OperationT::<Simd128MoveLaneOp>::input(this as *const OperationT<Simd128MoveLaneOp>, 1).base,
            ),
            *get_mut_0::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options),
            *get_mut_1::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options),
            *get_mut_2_2::<Simd128ReplaceLaneOpKind, u8, u8>(&raw mut options),
        )
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_simd128_move_lane_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<W>,
                Y,
                Z,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_simd128_move_lane_closure_2::<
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
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_2<usize>), rt::zeroed!(integer_sequence<usize>))
    }
}

impl FixedArityOperationT<2, Simd256LoadTransformOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_simd256_load_transform_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = Simd256LoadTransformOp::options(OperationT::<Simd256LoadTransformOp>::derived_this(
            this as *const OperationT<Simd256LoadTransformOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_5_args_transform_kind_6::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Simd256LoadTransformOp>::input(this as *const OperationT<Simd256LoadTransformOp>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Simd256LoadTransformOp>::input(this as *const OperationT<Simd256LoadTransformOp>, 1).base), *get_mut_0::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_1::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options), *get_mut_2_2::<LoadOpKind, Simd256LoadTransformOpTransformKind, i32>(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_simd256_load_transform_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_simd256_load_transform_closure_2::<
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
            T2_7,
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_2<usize>), rt::zeroed!(integer_sequence<usize>))
    }
}

impl FixedArityOperationT<2, WordBinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_word_binop_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_2<usize>,
    ) -> index::V<Word>
    where
        V: ReduceWordBinop<W, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options =
            WordBinopOp::options(OperationT::<WordBinopOp>::derived_this(this as *const OperationT<WordBinopOp>));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_4_args_word_representation_word_binop_op_kind::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<WordBinopOp>::input(this as *const OperationT<WordBinopOp>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<WordBinopOp>::input(this as *const OperationT<WordBinopOp>, 1).base), *get_mut_word_binop_op_kind_0(&raw mut options), *get_mut_word_binop_op_kind_1(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_word_binop_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> index::V<Word>
    where
        V: ReduceWordBinop<W, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_word_binop_closure::<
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
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_2<usize>), rt::zeroed!(integer_sequence_2<usize>))
    }
}

impl FixedArityOperationT<3, Word64Add3Op> {
    #[inline(always)]
    pub unsafe fn explode_impl_graph_visitor_assemble_output_graph_word64_add3_closure_3<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex
    where
        X: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<W>, T2_2, Z, T2_3, T2_7, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_3_args_op_index_27::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 1).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_graph_visitor_assemble_output_graph_word64_add3_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence<usize>,
        p4: integer_sequence_0<usize>,
    ) -> OpIndex
    where
        W: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<V>, T2, Y, Z, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_3_args_op_index_3::<V, W, X, Y, Z, T2, T2_2>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 1).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64Add3Op>::input_usize(this as *const OperationT<Word64Add3Op>, 2).base))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_word64_add3_closure_3<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<W>, T2_2, Z, T2_3, T2_7, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_graph_visitor_assemble_output_graph_word64_add3_closure_3::<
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
            T2_7,
        >(this, fn_, mapper, rt::zeroed!(integer_sequence<usize>), rt::zeroed!(integer_sequence_0<usize>))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_word64_add3_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        W: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<V>, T2, Y, Z, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_graph_visitor_assemble_output_graph_word64_add3_closure::<T, U, V, W, X, Y, Z, T2, T2_2>(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence<usize>),
            rt::zeroed!(integer_sequence_0<usize>),
        )
    }
}

impl FixedArityOperationT<4, Word64AddSub128BinopOp> {
    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_word64_add_sub128_binop_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = Word64AddSub128BinopOp::options(OperationT::<Word64AddSub128BinopOp>::derived_this(
            this as *const OperationT<Word64AddSub128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_5_args_op_index_word64_add_sub128_binop_op_kind_4::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 1).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 2).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 3).base), *get_mut_word64_add_sub128_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_impl_assemble_output_graph_word64_add_sub128_binop_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> OpIndex
    where
        W: ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<V>, T2, Y, Z, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        let mut options = Word64AddSub128BinopOp::options(OperationT::<Word64AddSub128BinopOp>::derived_this(
            this as *const OperationT<Word64AddSub128BinopOp>,
        ));
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_5_args_op_index_word64_add_sub128_binop_op_kind_3::<V, W, X, Y, Z, T2, T2_2>(&raw const fn_, <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 0).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 1).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 2).base), <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, OperationT::<Word64AddSub128BinopOp>::input_usize_3(this as *const OperationT<Word64AddSub128BinopOp>, 3).base), *get_mut_word64_add_sub128_binop_op_kind(&raw mut options))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_word64_add_sub128_binop_closure_2<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<W>,
                T2_2,
                Z,
                T2_3,
                T2_7,
                T2_5,
                T2_6,
            >,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_word64_add_sub128_binop_closure_2::<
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
            T2_7,
        >(this, fn_, mapper, rt::zeroed!(integer_sequence_4<usize>), rt::zeroed!(integer_sequence_1))
    }

    #[inline(always)]
    pub unsafe fn explode_assemble_output_graph_word64_add_sub128_binop_closure<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        W: ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<V>, T2, Y, Z, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        Self::explode_impl_assemble_output_graph_word64_add_sub128_binop_closure::<T, U, V, W, X, Y, Z, T2, T2_2>(
            this,
            fn_,
            mapper,
            rt::zeroed!(integer_sequence_4<usize>),
            rt::zeroed!(integer_sequence_1),
        )
    }
}

impl<
    Fn_: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    Derived: Copy,
    V_2: Copy,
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
>
    ExplodeImplAssembleOutputGraphAssumeMapClosure<
        Fn_,
        T,
        integer_sequence_0<usize>,
        integer_sequence_2<usize>,
        U,
        V,
        1,
        V_2,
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
    > for FixedArityOperationT<0, Derived>
where
    Derived: Options<V_2>,
    Fn_: CallWith2ArgsConstantOpKind<W, X, U, Y, T2_5, T2_6, T2_7, T2_3, T2_4>,
    *mut V_2: GetArgumentsLengthOpKind<W, X> + GetArgumentsLengthOpKind_2<X, W>,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: T,
        p3: integer_sequence_0<usize>,
        p4: integer_sequence_2<usize>,
    ) -> U {
        FixedArityOperationT::<0, Derived>::explode_impl_ref_2::<
            Fn_,
            T,
            U,
            V_2,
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
        >(this, fn_, mapper, p3, p4)
    }
}

impl<
    Fn_: Copy,
    Mapper: Copy,
    T: Copy,
    Derived: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>
    ExplodeImplAssembleOutputGraphAssumeMapClosure<
        Fn_,
        *mut Mapper,
        integer_sequence_1,
        integer_sequence_1,
        T,
        Mapper,
        0,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        (),
        (),
        (),
    > for FixedArityOperationT<1, Derived>
where
    Derived: Options<U>,
    Fn_: CallWith2Args<V, T, W, X, Y, Z, T2, T2_2, T2_3>,
    Mapper: Map,
    Self: InputCount,
    *mut U: Get<V>,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_1,
        p4: integer_sequence_1,
    ) -> T {
        FixedArityOperationT::<1, Derived>::explode_impl::<Fn_, Mapper, T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, fn_, mapper, p3, p4,
        )
    }
}

impl<
    Fn_: Copy,
    Mapper: Copy,
    T: Copy,
    Derived: Copy,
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
>
    ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
        Fn_,
        Mapper,
        integer_sequence_1,
        integer_sequence_4<usize>,
        T,
        0,
        1,
        2,
        3,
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
        (),
        (),
    > for FixedArityOperationT<1, Derived>
where
    Derived: Options<tuple_4<U, V, W, X>>,
    Fn_: CallWith5ArgsJsPrimitiveKind<U, V, W, X, T, Y, Z, T2, T2_2, T2_3, T2_4>,
    Mapper: Map,
    Self: InputCount,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_1,
        p4: integer_sequence_4<usize>,
    ) -> T {
        FixedArityOperationT::<1, Derived>::explode_impl_0_4::<Fn_, Mapper, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this, fn_, mapper, p3, p4,
        )
    }
}

impl<Fn_: Copy, Mapper: Copy, T: Copy, Derived: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ExplodeImplAssembleOutputGraphAssumeMapClosure<
        Fn_,
        *mut Mapper,
        integer_sequence_2<usize>,
        integer_sequence_0<usize>,
        T,
        Mapper,
        1,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        (),
        (),
        (),
        (),
        (),
    > for FixedArityOperationT<2, Derived>
where
    Fn_: CallWith2ArgsOpIndex<T, U, V, W, X, Y, Z, T2>,
    Mapper: Map,
    Self: InputCount,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence_0<usize>,
    ) -> T {
        FixedArityOperationT::<2, Derived>::explode_impl_ref_2::<Fn_, Mapper, T, U, V, W, X, Y, Z, T2>(
            this, fn_, mapper, p3, p4,
        )
    }
}

impl<
    Fn_: Copy,
    Mapper: Copy,
    T: Copy,
    Derived: Copy,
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
>
    ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
        Fn_,
        Mapper,
        integer_sequence_2<usize>,
        integer_sequence<usize>,
        T,
        1,
        0,
        1,
        2,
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
        T2_8,
    > for FixedArityOperationT<2, Derived>
where
    Derived: Options<tuple<U, V, W>>,
    Fn_: CallWith5Args<U, V, W, T, X, T2_5, T2_6, T2_7, T2_8, T2_3, T2_4>,
    Mapper: Map,
    Self: InputCount,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_2<usize>,
        p4: integer_sequence<usize>,
    ) -> T {
        FixedArityOperationT::<2, Derived>::explode_impl_2_3::<
            Fn_,
            Mapper,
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
            T2_7,
            T2_8,
        >(this, fn_, mapper, p3, p4)
    }
}

impl<Fn_: Copy, Mapper: Copy, T: Copy, Derived: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
        Fn_,
        Mapper,
        integer_sequence<usize>,
        integer_sequence_2<usize>,
        T,
        1,
        2,
        0,
        1,
        U,
        V,
        W,
        X,
        Y,
        Z,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for FixedArityOperationT<3, Derived>
where
    Derived: Options<U>,
    Fn_: CallWith5ArgsOpIndexGenericUnopOpKind<V, T, W, X, Y, Z>,
    Mapper: Map,
    Self: InputCount,
    *mut U: GetObjectConversionMut<V> + GetObjectConversionMut_2<V>,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence<usize>,
        p4: integer_sequence_2<usize>,
    ) -> T {
        FixedArityOperationT::<3, Derived>::explode_impl_3_2::<Fn_, Mapper, T, U, V, W, X, Y, Z>(
            this, fn_, mapper, p3, p4,
        )
    }
}

impl<
    Fn_: Copy,
    Mapper: Copy,
    T: Copy,
    Derived: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>
    ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
        Fn_,
        Mapper,
        integer_sequence_4<usize>,
        integer_sequence_1,
        T,
        1,
        2,
        3,
        0,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        T2_2,
        (),
        (),
        (),
        (),
        (),
        (),
    > for FixedArityOperationT<4, Derived>
where
    Derived: Options<U>,
    Fn_: CallWith5ArgsOpIndex<V, T, W, X, Y, Z, T2, T2_2>,
    Mapper: Map,
    Self: InputCount,
    *mut U: Get<V>,
{
    #[inline(always)]
    unsafe fn explode_impl(
        this: *const Self,
        fn_: Fn_,
        mapper: *mut Mapper,
        p3: integer_sequence_4<usize>,
        p4: integer_sequence_1,
    ) -> T {
        FixedArityOperationT::<4, Derived>::explode_impl::<Fn_, Mapper, T, U, V, W, X, Y, Z, T2, T2_2>(
            this, fn_, mapper, p3, p4,
        )
    }
}

pub trait ExplodeImplAssembleOutputGraphAssumeMapClosure<
    Fn_,
    T,
    U,
    V,
    W,
    Mapper,
    const OPTION_I0: usize,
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
    T2_9,
>: Sized
{
    unsafe fn explode_impl(this: *const Self, fn_: Fn_, mapper: T, p3: U, p4: V) -> W;
}

pub trait ExplodeImplAssembleOutputGraphChangeOrDeoptClosure<
    Fn_,
    Mapper,
    T,
    U,
    V,
    const INPUT_I1: usize,
    const OPTION_I0: usize,
    const OPTION_I1: usize,
    const OPTION_I2: usize,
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
    T2_9,
    T2_10,
>: Sized
{
    unsafe fn explode_impl(this: *const Self, fn_: Fn_, mapper: *mut Mapper, p3: T, p4: U) -> V;
}

impl LoadOp {
    #[inline(always)]
    pub unsafe fn explode_graph_visitor_output_graph_assembler_3<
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
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
        V: ReduceOperationWith7Args<ReduceLoadContinuation<W>, X, Y, T2, Z, T2_2, T2_3>,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_7_args_i32_4::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(
            &raw const fn_,
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, Self::base(this)),
            OutputGraphAssembler::<GraphVisitor<T>, VariableReducer<T>>::map_optional_op_index::<U>(
                mapper,
                Self::index(this),
            ),
            (*this).kind,
            (*this).loaded_rep,
            (*this).result_rep,
            (*this).offset,
            (*this).element_size_log2,
        )
    }

    #[inline(always)]
    pub unsafe fn explode_graph_visitor_output_graph_assembler_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<V>, X, Y, Z, T2, (), ()>,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_7_args_i32_3::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
        >(
            &raw const fn_,
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, Self::base(this)),
            OutputGraphAssembler::<GraphVisitor<T>, VariableReducer<T>>::map_optional_op_index::<U>(
                mapper,
                Self::index(this),
            ),
            (*this).kind,
            (*this).loaded_rep,
            (*this).result_rep,
            (*this).offset,
            (*this).element_size_log2,
        )
    }
}

impl StoreOp {
    #[inline(always)]
    pub unsafe fn explode_graph_visitor_output_graph_assembler<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *const Self,
        fn_: AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<T>, VariableReducer<T>, U>,
        mapper: *mut OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>,
    ) -> V
    where
        W: ReduceStore<V, X, Y, Z>,
        OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>>: Map,
    {
        AssembleOutputGraphToNumberOrNumericClosure::<GraphVisitor<T>, VariableReducer<T>, U>::call_with_11_args::<
            V,
            W,
            X,
            Y,
            Z,
        >(
            &raw const fn_,
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, Self::base(this)),
            OutputGraphAssembler::<GraphVisitor<T>, VariableReducer<T>>::map_optional_op_index::<U>(
                mapper,
                Self::index(this),
            ),
            <OutputGraphAssembler<GraphVisitor<T>, VariableReducer<T>> as Map>::map(mapper, Self::value(this)),
            (*this).kind,
            (*this).stored_rep,
            (*this).write_barrier,
            Self::memory_order(this),
            (*this).offset,
            (*this).element_size_log2,
            (*this).maybe_initializing_or_transitioning,
            Self::trusted_pointer_tag(this),
        )
    }
}
