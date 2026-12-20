// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/type_inference_reducer.rs, or alone.

use super::*;

impl<Next: Copy> TypeInferenceReducer<Next> {
    #[inline]
    pub unsafe fn reduce_operation<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: ReduceFrameState<Ts0, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceFrameStateContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load<T: Copy, U: Copy, V: Copy>(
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
        T: ReduceLoadWithArgs<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceLoadContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMajorGcForCompilerTesting<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMajorGCForCompilerTestingContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd128LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), W, (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: ReduceSimd128MoveLane<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd128MoveLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd256LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), W, (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceTaggedBitcastContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceWord64Add3<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceWord64Add3Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), W, (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), W, (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<
        Op: Copy,
        Continuation: Copy,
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
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
        T2_18: Copy,
        T2_19: Copy,
        T2_20: Copy,
        T2_21: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, T, U, T2_18, T2_19, T2_20, T2_21, Z, T2, (), (), T2_2, T2_3> + New<Next>,
        Op: OutputsRep,
        Self: GetType + RefineTypeFromInputGraph,
    {
        let og_index = <Continuation as ReduceInputGraph<
            Op,
            T,
            U,
            T2_18,
            T2_19,
            T2_20,
            T2_21,
            Z,
            T2,
            (),
            (),
            T2_2,
            T2_3,
        >>::reduce_input_graph(
            &mut <Continuation as New<Next>>::new(this as *mut Next), ig_index, operation
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = <Self as GetType>::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                <Self as RefineTypeFromInputGraph>::refine_type_from_input_graph(
                    this,
                    og_index,
                    &raw const og_type,
                    &raw const ig_type,
                );
            }
        }
        og_index
    }
}

impl TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> {
    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let index = ReduceGotoContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        let og_index =
            ReduceFrameStateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceFrameStateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FrameStateOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        let og_index = ReduceLoadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceLoadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        let og_index = ReduceMajorGCForCompilerTestingContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceMajorGCForCompilerTestingContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MajorGCForCompilerTestingOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128LoadTransformOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128MoveLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd128MoveLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128MoveLaneOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256LoadTransformOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        let og_index =
            ReduceTaggedBitcastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceTaggedBitcastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TaggedBitcastOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        let og_index =
            ReduceWord64Add3Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            >(
                &mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word64Add3Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        let og_index = ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word64AddSub128BinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<Ts0, ReduceFrameStateContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFrameState<Ts0, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation::<Ts0, T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperationWith7Args<ReduceLoadContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceLoadWithArgs<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMajorGcForCompilerTesting<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_major_gc_for_compiler_testing::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
        OpIndex,
        ReduceSimd128LoadTransformContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_load_transform::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
        ReduceSimd128MoveLaneContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128MoveLane<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_move_lane::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
        OpIndex,
        ReduceSimd256LoadTransformContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_load_transform::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_tagged_bitcast::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWord64Add3<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_add3::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_add_sub128_binop::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<
    Op: Copy,
    Continuation: Copy,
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
    T2_6: Copy,
    T2_7: Copy,
    T2_8: Copy,
    T2_9: Copy,
    T2_10: Copy,
    T2_11: Copy,
    T2_12: Copy,
    T2_13: Copy,
    T2_14: Copy,
    T2_15: Copy,
    T2_16: Copy,
    T2_17: Copy,
    T2_18: Copy,
    T2_19: Copy,
    T2_20: Copy,
    T2_21: Copy,
>
    ReduceInputGraphOperation<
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
        0,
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
    > for TypeInferenceReducer<Next>
where
    Continuation: ReduceInputGraph<Op, T, U, T2_18, T2_19, T2_20, T2_21, Z, T2, (), (), T2_2, T2_3> + New<Next>,
    Op: OutputsRep,
    Self: GetType + RefineTypeFromInputGraph,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_input_graph_operation::<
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
        >(this, ig_index, operation)
    }
}

impl<Next: Copy, T: Copy> Bind<T, (), (), (), (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    T: GraphZone + OutputGraph,
    Self: Asm<T>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
        ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
        ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { TypeInferenceReducer::<Next>::bind::<T>(this, new_block) }
}
