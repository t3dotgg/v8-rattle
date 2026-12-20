// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/value-numbering-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/value_numbering_reducer.rs, or alone.

use super::*;

impl<Next: Copy> ValueNumberingReducer<Next> {
    #[inline]
    pub unsafe fn reduce_frame_state<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceFrameState<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceFrameState<Args0, W, X, Y, (), X, (), (), ()>>::reduce_frame_state(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<FrameStateOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<FrameStateOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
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
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceLoadWithArgs<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceLoadWithArgs<W, X, Y, (), X, (), (), ()>>::reduce_load(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        Self::update_epoch_2::<LoadOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_load_op::<T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceMajorGcForCompilerTesting<OpIndex, W, X, (), (), (), (), Y, Y, ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceMajorGcForCompilerTesting<OpIndex, W, X, (), (), (), (), Y, Y, ()>>::reduce_major_gc_for_compiler_testing(this as *mut U);
        Self::update_epoch::<MajorGCForCompilerTestingOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<MajorGCForCompilerTestingOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceTaggedBitcast<Args0, W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceTaggedBitcast<Args0, W, X, Y, (), X, (), (), ()>>::reduce_tagged_bitcast(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
        );
        Self::update_epoch_2::<TaggedBitcastOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<TaggedBitcastOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_load_transform<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128LoadTransform<OpIndex, W, X, Y, (), X, X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128LoadTransform<OpIndex, W, X, Y, (), X, X, (), (), (), ()>>::reduce_simd128_load_transform(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch_2::<Simd128LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd128LoadTransformOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd128_move_lane<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd128MoveLane<W, X, Y, (), X, (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd128MoveLane<W, X, Y, (), X, (), (), ()>>::reduce_simd128_move_lane(
            this as *mut U,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        Self::update_epoch::<Simd128MoveLaneOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Simd128MoveLaneOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_simd256_load_transform<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + Get + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceSimd256LoadTransform<OpIndex, W, X, Y, (), X, X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceSimd256LoadTransform<OpIndex, W, X, Y, (), X, X, (), (), (), ()>>::reduce_simd256_load_transform(this as *mut U, args, args_2, args_3, args_4, args_5);
        Self::update_epoch_2::<Simd256LoadTransformOp, T>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find_2::<Simd256LoadTransformOp, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add3<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord64Add3<Args0, W, X, Y, (), X, X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result = <U as ReduceWord64Add3<Args0, W, X, Y, (), X, X, (), (), (), ()>>::reduce_word64_add3(
            this as *mut U,
            args,
            args_2,
            args_3,
        );
        Self::update_epoch::<Word64Add3Op>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word64Add3Op, T, V>(this, result)
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + PhaseZone + CurrentBlock,
        Self: Asm<T>,
        U: ReduceWord64AddSub128Binop<Args0, W, X, Y, (), X, X, (), (), (), ()>,
        V: RemoveLast,
    {
        let next_index = Graph::next_operation_index(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        let result =
            <U as ReduceWord64AddSub128Binop<Args0, W, X, Y, (), X, X, (), (), (), ()>>::reduce_word64_add_sub128_binop(
                this as *mut U,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
        Self::update_epoch::<Word64AddSub128BinopOp>(this, next_index);
        if should_skip_optimization_step() {
            return result;
        }
        Self::add_or_find::<Word64AddSub128BinopOp, T, V>(this, result)
    }
}

impl<T: Copy, U: Copy> Bind<(), (), (), (), (), (), (), (), (), (), (), (), ()>
    for ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, block: *mut Block) {
        ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::bind(this, block)
    }
}

rt::forward!(ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>> as Bind<(), (), (), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, block: *mut Block) = ValueNumberingReducer::<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>::bind);
