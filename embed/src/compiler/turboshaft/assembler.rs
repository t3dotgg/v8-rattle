// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.cc, src/compiler/turboshaft/assembler.h
// What libv8.so has in another form than src/compiler/turboshaft/assembler.rs, or alone.

use super::*;
use crate::lib::type_traits::CallWithInner;
use crate::src::base::logging::unreachable;
use crate::src::compiler::turboshaft::dataview_lowering_reducer::{Word32ShiftRightArithmetic, Word32ShiftRightLogical};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::{Float32IsFinite, Float64IsFinite, Float64IsNan};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::WordPtrShiftLeft;
use crate::src::compiler::turboshaft::machine_lowering_reducer::Int32AddCheckOverflow;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{RotateRight, Shift};
use crate::src::compiler::turboshaft::variable_reducer::ReduceGoto_2;
use crate::src::wasm::wasm_objects::WasmContinuationObject;
use crate::test_::cctest::test_api;

pub unsafe fn resolve_all_object<A: Copy, const N: usize, T: Copy, U: Copy>(
    assembler: *mut A,
    const_or_values: *const tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>,
) -> tuple<V<Object>, V<WordWithBits<N>>, V<Word32>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>>:
        Resolve<WordWithBits<N>, T> + Resolve<Word32, u32>,
{
    apply_resolve_all_closure::<A, N, T, U>(
        &mut ResolveAllClosure::<A, tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>> {
            assembler,
            _of: std::marker::PhantomData,
        },
        const_or_values,
    )
}

impl<A: Copy> ResolveAll<tuple_0, tuple_0, tuple_0, ()> for *mut A {
    #[inline(always)]
    unsafe fn resolve_all(assembler: Self, const_or_values: tuple_0) -> tuple_0 {
        resolve_all_tuple::<A>(assembler, const_or_values)
    }
}

impl<T: Copy, U: Copy, A: Copy, V: Copy>
    ResolveAll<*const TupleConstOrV<ConstOrV<T, U>>, TupleV<index::V<T>>, TupleConstOrV<ConstOrV<T, U>>, V> for *mut A
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, V>>>>: Resolve<T, U>,
{
    #[inline(always)]
    unsafe fn resolve_all(
        assembler: Self,
        const_or_values: *const TupleConstOrV<ConstOrV<T, U>>,
    ) -> TupleV<index::V<T>> {
        resolve_all_const_or_v_tuple::<A, T, U, V>(assembler, const_or_values)
    }
}

impl<T: Copy, A: Copy, U: Copy> ResolveAll<*const TupleV<V<T>>, TupleV<V<T>>, TupleV<V<T>>, U> for *mut A {
    #[inline(always)]
    unsafe fn resolve_all(assembler: Self, const_or_values: *const TupleV<V<T>>) -> TupleV<V<T>> {
        resolve_all::<A, T, U>(assembler, const_or_values)
    }
}

impl<A: Copy, T: Copy> ResolveAll<*const TupleWord32ConstOrV, TupleVV<V<Word32>>, TupleWord32ConstOrV, T> for *mut A
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn resolve_all(assembler: Self, const_or_values: *const TupleWord32ConstOrV) -> TupleVV<V<Word32>> {
        resolve_all_word32::<A, T>(assembler, const_or_values)
    }
}

impl<const N: usize, T: Copy, A: Copy, U: Copy>
    ResolveAll<
        *const tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>,
        tuple<V<Object>, V<WordWithBits<N>>, V<Word32>>,
        tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>,
        U,
    > for *mut A
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>>:
        Resolve<WordWithBits<N>, T> + Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn resolve_all(
        assembler: Self,
        const_or_values: *const tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>,
    ) -> tuple<V<Object>, V<WordWithBits<N>>, V<Word32>> {
        resolve_all_object::<A, N, T, U>(assembler, const_or_values)
    }
}

impl<A: Copy, const N: usize, T: Copy>
    ResolveAllClosure<A, tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>>
{
    #[inline]
    pub unsafe fn call<U: Copy>(
        this: *const Self,
        args: V<Object>,
        args_2: *const ConstOrV<WordWithBits<N>, T>,
        args_3: *const ConstOrV<Word32, u32>,
    ) -> tuple<V<Object>, V<WordWithBits<N>>, V<Word32>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>>:
            Resolve<WordWithBits<N>, T> + Resolve<Word32, u32>,
    {
        tuple::<V<Object>, V<WordWithBits<N>>, V<Word32>>::with_3_u(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<A, U>>>>::resolve::<Object>(rt::base_after::<AssemblerData, _, _>((*this).assembler), args), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>> as Resolve<WordWithBits<N>, T>>::resolve(rt::base_after::<AssemblerData, _, _>((*this).assembler), args_2), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>> as Resolve<Word32, u32>>::resolve(rt::base_after::<AssemblerData, _, _>((*this).assembler), args_3))
    }
}

impl<A: Copy> test_api::Call<tuple_0, 0, (), ()> for ResolveAllClosure<A, tuple_0> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> tuple_0 { ResolveAllClosure::<A, tuple_0>::call(this) }
}

impl<const N: usize, T: Copy, A: Copy, U: Copy>
    CallWith3Args<
        V<Object>,
        *const ConstOrV<WordWithBits<N>, T>,
        *const ConstOrV<Word32, u32>,
        tuple<V<Object>, V<WordWithBits<N>>, V<Word32>>,
        V<Object>,
        ConstOrV<WordWithBits<N>, T>,
        ConstOrV<Word32, u32>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        U,
    > for ResolveAllClosure<A, tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, U>>>>:
        Resolve<WordWithBits<N>, T> + Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: V<Object>,
        args_2: *const ConstOrV<WordWithBits<N>, T>,
        args_3: *const ConstOrV<Word32, u32>,
    ) -> tuple<V<Object>, V<WordWithBits<N>>, V<Word32>> {
        ResolveAllClosure::<A, tuple<V<Object>, ConstOrV<WordWithBits<N>, T>, ConstOrV<Word32, u32>>>::call::<U>(
            this, args, args_2, args_3,
        )
    }
}

impl<const LOOP: bool, Ts0: Copy> LabelBase<LOOP, Ts0> {
    #[inline]
    pub unsafe fn bind<A: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> TupleBoolV<index::V<Ts0>>
    where
        A: Bind,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<Ts0, V>,
    {
        if !<A as Bind>::bind(assembler, (*this).data.block) {
            return tuple_cat_tuple_tuple::<
                *mut TupleBool,
                TupleV<index::V<Ts0>>,
                TupleBoolV<index::V<Ts0>>,
                tuple_2<*mut bool, *mut index::V<Ts0>>,
                index::V<Ts0>,
                tuple_1_2<*mut bool>,
                *mut bool,
                index::V<Ts0>,
                bool,
                bool,
            >(&mut TupleBool::new(false), &mut TupleV::<index::V<Ts0>>::new());
        }
        tuple_cat_tuple_tuple::<
            *mut TupleBool,
            TupleV<index::V<Ts0>>,
            TupleBoolV<index::V<Ts0>>,
            tuple_2<*mut bool, *mut index::V<Ts0>>,
            index::V<Ts0>,
            tuple_1_2<*mut bool>,
            *mut bool,
            index::V<Ts0>,
            bool,
            bool,
        >(&mut TupleBool::new(true), &mut Self::materialize_phis::<A, T, U, V>(this, assembler))
    }

    #[inline]
    pub unsafe fn materialize_phis<A: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        assembler: *mut A,
    ) -> TupleV<index::V<Ts0>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<Ts0, V>,
    {
        Self::materialize_phis_impl::<A, T, U, V>(assembler, &raw mut (*this).data, rt::zeroed!(integer_sequence_1))
    }

    #[inline]
    pub unsafe fn materialize_phis_impl<A: Copy, T: Copy, U: Copy, V: Copy>(
        assembler: *mut A,
        data: *mut LabelBaseBlockData<LOOP, Ts0>,
        p3: integer_sequence_1,
    ) -> TupleV<index::V<Ts0>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<Ts0, V>,
    {
        let predecessor_count = Block::predecessor_count((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return TupleV::from_u(*<SmallVector<index::V<Ts0>, 2>>::index_mut(
                get_mut_v_small_vector::<Ts0>(&raw mut (*data).recorded_values),
                0,
            ));
        }
        // Construct Phis.
        TupleV::from_u(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>> as Phi<Ts0, V>>::phi(
            rt::base_after::<AssemblerData, _, _>(assembler),
            &vector_of::<SmallVector<index::V<Ts0>, 2>, index::V<Ts0>>(get_mut_v_small_vector::<Ts0>(
                &raw mut (*data).recorded_values,
            )),
        ))
    }
}

impl<const LOOP: bool, const N: usize> LabelBaseObject<LOOP, WordWithBits<N>> {
    #[inline]
    pub unsafe fn materialize_phis_impl<A: Copy, T: Copy>(
        assembler: *mut A,
        data: *mut LabelBaseBlockDataObject<LOOP, WordWithBits<N>>,
        p3: integer_sequence<usize>,
    ) -> tuple<V<Object>, V<WordWithBits<N>>, V<Word32>>
    where
        A: GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>:
            PhiOpIndex<(), (), ()> + Phi<WordWithBits<N>, ()>,
    {
        let predecessor_count = Block::predecessor_count((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return tuple::with_3_u(
                *<SmallVector<V<Object>, 2>>::index_mut(
                    get_mut_0_2::<
                        SmallVector<V<Object>, 2>,
                        SmallVector<V<WordWithBits<N>>, 2>,
                        SmallVector<V<Word32>, 2>,
                    >(&raw mut (*data).recorded_values),
                    0,
                ),
                *<SmallVector<V<WordWithBits<N>>, 2>>::index_mut(
                    get_mut_1_2::<
                        SmallVector<V<Object>, 2>,
                        SmallVector<V<WordWithBits<N>>, 2>,
                        SmallVector<V<Word32>, 2>,
                    >(&raw mut (*data).recorded_values),
                    0,
                ),
                *<SmallVector<V<Word32>, 2>>::index_mut(
                    get_mut_2::<
                        SmallVector<V<Object>, 2>,
                        SmallVector<V<WordWithBits<N>>, 2>,
                        SmallVector<V<Word32>, 2>,
                        2,
                        64,
                    >(&raw mut (*data).recorded_values),
                    0,
                ),
            );
        }
        // Construct Phis.
        tuple::with_3_u(
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<A, T>>>>::phi_object::<()>(
                rt::base_after::<AssemblerData, _, _>(assembler),
                &vector_of::<SmallVector<V<Object>, 2>, V<Object>>(get_mut_0_2::<
                    SmallVector<V<Object>, 2>,
                    SmallVector<V<WordWithBits<N>>, 2>,
                    SmallVector<V<Word32>, 2>,
                >(&raw mut (*data).recorded_values)),
            ),
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>> as Phi<WordWithBits<N>, ()>>::phi(
                rt::base_after::<AssemblerData, _, _>(assembler),
                &vector_of::<SmallVector<V<WordWithBits<N>>, 2>, V<WordWithBits<N>>>(get_mut_1_2::<
                    SmallVector<V<Object>, 2>,
                    SmallVector<V<WordWithBits<N>>, 2>,
                    SmallVector<V<Word32>, 2>,
                >(
                    &raw mut (*data).recorded_values,
                )),
            ),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<A, T>>>>::phi::<()>(
                rt::base_after::<AssemblerData, _, _>(assembler),
                &vector_of::<SmallVector<V<Word32>, 2>, V<Word32>>(get_mut_2::<
                    SmallVector<V<Object>, 2>,
                    SmallVector<V<WordWithBits<N>>, 2>,
                    SmallVector<V<Word32>, 2>,
                    2,
                    64,
                >(&raw mut (*data).recorded_values)),
            ),
        )
    }
}

impl LabelBaseWord32 {
    #[inline]
    pub unsafe fn materialize_phis_impl<A: Copy, T: Copy>(
        assembler: *mut A,
        data: *mut LabelBaseBlockDataWord32,
        p3: integer_sequence_2<usize>,
    ) -> TupleVV<V<Word32>>
    where
        A: GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: PhiOpIndex<(), (), ()>,
    {
        let predecessor_count = Block::predecessor_count((*data).block) as usize;
        // If this label has no values, we don't need any Phis.
        // If this block does not have any predecessors, we shouldn't call this.
        // With 1 predecessor, we don't need any Phis.
        if predecessor_count == 1 {
            return TupleVV::with_2_u(
                *<SmallVector<V<Word32>, 2>>::index_mut(get_mut_word32_0(&raw mut (*data).recorded_values), 0),
                *<SmallVector<V<Word32>, 2>>::index_mut(get_mut_word32_1(&raw mut (*data).recorded_values), 0),
            );
        }
        // Construct Phis.
        TupleVV::with_2_u(
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<A, T>>>>::phi::<()>(
                rt::base_after::<AssemblerData, _, _>(assembler),
                &vector_of::<SmallVector<V<Word32>, 2>, V<Word32>>(get_mut_word32_0(&raw mut (*data).recorded_values)),
            ),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<A, T>>>>::phi::<()>(
                rt::base_after::<AssemblerData, _, _>(assembler),
                &vector_of::<SmallVector<V<Word32>, 2>, V<Word32>>(get_mut_word32_1(&raw mut (*data).recorded_values)),
            ),
        )
    }
}

impl<A: Copy, Ts0: Copy, const LOOP: bool, T: Copy, U: Copy, V: Copy>
    BindWithAssembler<A, TupleBoolV<index::V<Ts0>>, T, U, V> for LabelBase<LOOP, Ts0>
where
    A: Bind,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<Ts0, V>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, assembler: *mut A, bind_location: SourceLocation) -> TupleBoolV<index::V<Ts0>> {
        LabelBase::<LOOP, Ts0>::bind::<A, T, U, V>(this, assembler, bind_location)
    }
}

impl<A: Copy, const N: usize, const LOOP: bool, T: Copy>
    BindWithAssembler<A, tuple_4<bool, V<Object>, V<WordWithBits<N>>, V<Word32>>, T, (), ()>
    for LabelBaseObject<LOOP, WordWithBits<N>>
where
    A: Bind + GeneratingUnreachableOperations,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>:
        PhiOpIndex<(), (), ()> + Phi<WordWithBits<N>, ()>,
{
    #[inline(always)]
    unsafe fn bind(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> tuple_4<bool, V<Object>, V<WordWithBits<N>>, V<Word32>> {
        LabelBaseObject::<LOOP, WordWithBits<N>>::bind::<A, T>(this, assembler, bind_location)
    }
}

impl<A: Copy, T: Copy> BindWithAssembler<A, TupleBoolWord32, T, (), ()> for LabelBaseWord32
where
    A: Bind + GeneratingUnreachableOperations,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: PhiOpIndex<(), (), ()>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, assembler: *mut A, bind_location: SourceLocation) -> TupleBoolWord32 {
        LabelBaseWord32::bind::<A, T>(this, assembler, bind_location)
    }
}

impl<A: Copy, const LOOP: bool> BindWithAssembler<A, TupleBool, (), (), ()> for LabelBase_2<LOOP>
where
    A: Bind,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, assembler: *mut A, bind_location: SourceLocation) -> TupleBool {
        LabelBase_2::<LOOP>::bind::<A>(this, assembler, bind_location)
    }
}

impl<Ts0: Copy>
    LoopLabel<
        LabelBase<true, Ts0>,
        LabelBaseBlockData<true, Ts0>,
        optional_2<TupleV<V<Ts0>>, OptionalMoveBaseTrue<TupleV<V<Ts0>>, __optional_copy_base<TupleV<V<Ts0>>>>>,
    >
{
    #[inline]
    pub unsafe fn end_loop<A: Copy, T: Copy>(this: *mut Self, assembler: *mut A)
    where
        A: Bind + OutputGraph + FinalizeLoop,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<Ts0, ()> + Goto,
    {
        // First, we need to bind the backedge block.
        let mut bind_result = LabelBase::<true, Ts0>::bind::<A, T, (), ()>(
            this as *mut LabelBase<true, Ts0>,
            assembler,
            SourceLocation::current_if_debug(),
        );
        // `Bind` returns a tuple with a `bool` as first entry that indicates
        // whether the block was bound. The rest of the tuple contains the phi
        // values. Check if this block was bound (aka is reachable).
        if *get_mut_v::<Ts0>(&raw mut bind_result) {
            // The block is bound.
            // Now we build a jump from this block to the loop header.
            // Remove the "bound"-flag from the beginning of the tuple.
            let values = tuple_drop_1_tuple::<TupleBoolV<V<Ts0>>, TupleV<V<Ts0>>, V<Ts0>, bool>(&raw mut bind_result);
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>> as Goto>::goto(
                rt::base_after::<AssemblerData, _, _>(assembler),
                (*this).loop_header_data.block,
            );
            // Finalize Phis in the loop header.
            Self::fix_loop_phis::<A>(this, assembler, &raw const values);
        }
        <A as FinalizeLoop>::finalize_loop(assembler, (*this).loop_header_data.block);
    }
}

impl<T: Copy, U: Copy> EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>> {
    #[inline]
    pub unsafe fn reduce_catch_block_begin_2<V: Copy>(this: *mut Self) -> index::V<Object>
    where
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: PhiOpIndex<V, (), ()>,
    {
        // catch_block_begin have a single output, so they never have projections,
        // but additionally split-edge can transform CatchBlockBeginOp into PhiOp,
        // which means that there is no guarantee here that Next::catch_block_begin is
        // indeed a catch_block_begin (which means that the .Cast<> of the generic
        // ReduceOperation could fail on catch_block_begin).
        ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_catch_block_begin_2::<
            GraphEmitter<StackBottom<T, U>>,
            V,
            (),
            (),
        >(this as *mut ReducerBase<GraphEmitter<StackBottom<T, U>>>)
    }

    #[inline]
    pub unsafe fn reduce_operation_constant_constant_op_kind<Args1: Copy>(
        this: *mut Self,
        args: ConstantOpKind,
        args_2: Args1,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        Self: Asm<T> + WrapInTupleIfNeeded<ConstantOp>,
        OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
    {
        let new_idx =
            ReduceConstantContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(
                this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            )
            .reduce::<Args1, GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), ()>(args, args_2);
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<ConstantOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<ConstantOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>,
        GraphEmitter<StackBottom<T, U>>: uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<
                Args0,
                GraphEmitter<StackBottom<T, U>>,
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
        let new_idx = ReduceConvertUntaggedToJSPrimitiveContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).reduce::<Args0, GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<ConvertUntaggedToJSPrimitiveOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>:
            uniform_reducer_adapter::ReduceFloatIs<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<FloatIsOp>,
    {
        let new_idx = ReduceFloatIsContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).reduce::<Args0, GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>(args, args_2, args_3);
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<FloatIsOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<FloatIsOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_op_index<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>:
            ReduceFrameState<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<FrameStateOp>,
    {
        let new_idx = ReduceFrameStateContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).reduce::<Args0, GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>(args, args_2, args_3);
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<FrameStateOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<FrameStateOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_goto_block_2(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex
    where
        T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
        Self: Asm<T> + WrapInTupleIfNeeded<GotoOp>,
    {
        let new_idx =
            ReduceGotoContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(
                this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            )
            .reduce::<ReducerBase<GraphEmitter<StackBottom<T, U>>>, GraphEmitter<StackBottom<T, U>>, (), ()>(
                args, args_2,
            )
            .base;
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<GotoOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<GotoOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_op_index_2(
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
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        Self: Asm<T> + WrapInTupleIfNeeded<LoadOp>,
    {
        let new_idx =
            ReduceLoadContinuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(
                this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            )
            .reduce::<GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<LoadOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<LoadOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing_2(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        Self: Asm<T> + WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>,
    {
        let new_idx = ReduceMajorGCForCompilerTestingContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), (), ()>();
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<MajorGCForCompilerTestingOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform<Args0: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>: ReduceSimd128LoadTransform<Args0, V, (), (), (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<Simd128LoadTransformOp>,
    {
        let new_idx = ReduceSimd128LoadTransformContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<Args0, GraphEmitter<StackBottom<T, U>>, V, (), (), (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5,
        );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd128LoadTransformOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd128LoadTransformOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        Self: Asm<T> + WrapInTupleIfNeeded<Simd128MoveLaneOp>,
    {
        let new_idx = ReduceSimd128MoveLaneContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5,
        );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd128MoveLaneOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd128MoveLaneOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform<Args0: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>: ReduceSimd256LoadTransform<Args0, V, (), (), (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<Simd256LoadTransformOp>,
    {
        let new_idx = ReduceSimd256LoadTransformContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<Args0, GraphEmitter<StackBottom<T, U>>, V, (), (), (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5,
        );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd256LoadTransformOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd256LoadTransformOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast<Args0: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>:
            ReduceTaggedBitcast<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<TaggedBitcastOp>,
    {
        let new_idx = ReduceTaggedBitcastContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<Args0, GraphEmitter<StackBottom<T, U>>, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4,
        );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<TaggedBitcastOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<TaggedBitcastOp>(op),
            V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3<Args0: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>: ReduceWord64Add3<Args0, V, (), (), (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<Word64Add3Op>,
    {
        let new_idx =
            ReduceWord64Add3Continuation::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::new(
                this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
            )
            .reduce::<Args0, GraphEmitter<StackBottom<T, U>>, V, (), (), (), (), (), (), (), (), ()>(
                args, args_2, args_3,
            );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Word64Add3Op>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Word64Add3Op>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop<Args0: Copy, V: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<T, U>>: ReduceWord64AddSub128Binop<Args0, V, (), (), (), (), (), (), (), (), ()>,
        T: OutputGraph,
        Self: Asm<T> + WrapInTupleIfNeeded<Word64AddSub128BinopOp>,
    {
        let new_idx = ReduceWord64AddSub128BinopContinuation::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>)
        .reduce::<Args0, GraphEmitter<StackBottom<T, U>>, V, (), (), (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5,
        );
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Word64AddSub128BinopOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Word64AddSub128BinopOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl<T: Copy> EmitProjectionReducer<ValueNumberingReducer<T>> {
    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive<
        Args0: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<Args0, X, Y, (), (), (), (), Z, Z, ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>,
    {
        let new_idx = ReduceConvertUntaggedToJSPrimitiveContinuation::<ValueNumberingReducer<T>>::new(
            this as *mut ValueNumberingReducer<T>,
        )
        .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<ConvertUntaggedToJSPrimitiveOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: uniform_reducer_adapter::ReduceFloatIs<Args0, X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<FloatIsOp>,
    {
        let new_idx = ReduceFloatIsContinuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
            .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<FloatIsOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<FloatIsOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state_op_index<
        Args0: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceFrameState<Args0, X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<FrameStateOp>,
    {
        let new_idx =
            ReduceFrameStateContinuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
                .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<FrameStateOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<FrameStateOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_load_op_index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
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
        U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceLoadWithArgs<X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<LoadOp>,
    {
        let new_idx = ReduceLoadContinuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
            .reduce_op_index::<U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<LoadOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<LoadOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceMajorGcForCompilerTesting<OpIndex, X, Y, (), (), (), (), Z, Z, ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>,
    {
        let new_idx = ReduceMajorGCForCompilerTestingContinuation::<ValueNumberingReducer<T>>::new(
            this as *mut ValueNumberingReducer<T>,
        )
        .reduce_2::<U, V, W, X, Y, Z>();
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<MajorGCForCompilerTestingOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceTaggedBitcast<Args0, X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<TaggedBitcastOp>,
    {
        let new_idx =
            ReduceTaggedBitcastContinuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
                .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3, args_4);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<TaggedBitcastOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<TaggedBitcastOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform_op_index<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceSimd128LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<Simd128LoadTransformOp>,
    {
        let new_idx = ReduceSimd128LoadTransformContinuation::<ValueNumberingReducer<T>>::new(
            this as *mut ValueNumberingReducer<T>,
        )
        .reduce_op_index::<U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd128LoadTransformOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd128LoadTransformOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane_op_index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceSimd128MoveLane<X, Y, Z, (), Y, (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<Simd128MoveLaneOp>,
    {
        let new_idx =
            ReduceSimd128MoveLaneContinuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
                .reduce_2::<U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd128MoveLaneOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd128MoveLaneOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform_op_index<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceSimd256LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<Simd256LoadTransformOp>,
    {
        let new_idx = ReduceSimd256LoadTransformContinuation::<ValueNumberingReducer<T>>::new(
            this as *mut ValueNumberingReducer<T>,
        )
        .reduce_op_index::<U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Simd256LoadTransformOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Simd256LoadTransformOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3<Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceWord64Add3<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<Word64Add3Op>,
    {
        let new_idx =
            ReduceWord64Add3Continuation::<ValueNumberingReducer<T>>::new(this as *mut ValueNumberingReducer<T>)
                .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Word64Add3Op>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Word64Add3Op>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop<
        Args0: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        U: OutputGraph + PhaseZone + CurrentBlock,
        ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
        V: ReduceWord64AddSub128Binop<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
        W: RemoveLast,
        Self: Asm<U> + WrapInTupleIfNeeded<Word64AddSub128BinopOp>,
    {
        let new_idx = ReduceWord64AddSub128BinopContinuation::<ValueNumberingReducer<T>>::new(
            this as *mut ValueNumberingReducer<T>,
        )
        .reduce_2::<Args0, U, V, W, X, Y, Z>(args, args_2, args_3, args_4, args_5);
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), new_idx) as *const Operation;
        <Self as WrapInTupleIfNeeded<Word64AddSub128BinopOp>>::wrap_in_tuple_if_needed(
            this,
            Operation::cast::<Word64AddSub128BinopOp>(op),
            index::V::<Any>::from_op_index(new_idx),
        )
        .base
    }
}

impl<Args1: Copy, T: Copy, U: Copy>
    ReduceOperationWith2Args<
        Args1,
        ReduceConstantContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    Self: Asm<T> + WrapInTupleIfNeeded<ConstantOp>,
    OperationT<ConstantOp>: Make<ConstantOpKind, Args1, ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ConstantOpKind, args_2: Args1) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_constant_constant_op_kind::<Args1>(this, args, args_2)
    }
}

impl<Args0: Copy, T: Copy, U: Copy>
    ReduceOperationWith5ArgsJsPrimitiveKind<
        Args0,
        ReduceConvertUntaggedToJSPrimitiveContinuation<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        >,
        (),
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>,
    GraphEmitter<StackBottom<T, U>>: uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<
            Args0,
            GraphEmitter<StackBottom<T, U>>,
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
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_convert_untagged_to_js_primitive::<Args0>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy>
    ReduceOperationWith3ArgsNumericKind<
        Args0,
        ReduceFloatIsContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>:
        uniform_reducer_adapter::ReduceFloatIs<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<FloatIsOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_float_is::<Args0>(this, args, args_2, args_3)
    }
}

impl<Args0: Copy, T: Copy, U: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<
        Args0,
        ReduceFrameStateContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>:
        ReduceFrameState<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<FrameStateOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_frame_state_op_index::<Args0>(this, args, args_2, args_3)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
        Args0,
        ReduceSimd128LoadTransformContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        V,
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>: ReduceSimd128LoadTransform<Args0, V, (), (), (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<Simd128LoadTransformOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_simd128_load_transform::<Args0, V>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
        Args0,
        ReduceSimd256LoadTransformContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        V,
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>: ReduceSimd256LoadTransform<Args0, V, (), (), (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<Simd256LoadTransformOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_simd256_load_transform::<Args0, V>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy>
    ReduceOperationWith4Args<
        Args0,
        ReduceTaggedBitcastContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        (),
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>:
        ReduceTaggedBitcast<Args0, GraphEmitter<StackBottom<T, U>>, (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<TaggedBitcastOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_tagged_bitcast::<Args0>(this, args, args_2, args_3, args_4)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndex<
        Args0,
        ReduceWord64Add3Continuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        V,
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>: ReduceWord64Add3<Args0, V, (), (), (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<Word64Add3Op>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: Args0, args_3: Args0) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_word64_add3::<Args0, V>(this, args, args_2, args_3)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndex<
        Args0,
        ReduceWord64AddSub128BinopContinuation<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        V,
        (),
        (),
        (),
        (),
        (),
    > for EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
where
    GraphEmitter<StackBottom<T, U>>: ReduceWord64AddSub128Binop<Args0, V, (), (), (), (), (), (), (), (), ()>,
    T: OutputGraph,
    Self: Asm<T> + WrapInTupleIfNeeded<Word64AddSub128BinopOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_operation_word64_add_sub128_binop::<Args0, V>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith5ArgsJsPrimitiveKind<
        Args0,
        ReduceConvertUntaggedToJSPrimitiveContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<Args0, X, Y, (), (), (), (), Z, Z, ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<ConvertUntaggedToJSPrimitiveOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_convert_untagged_to_js_primitive::<
            Args0,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith3ArgsNumericKind<Args0, ReduceFloatIsContinuation<ValueNumberingReducer<T>>, U, V, W, X, Y, Z>
    for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: uniform_reducer_adapter::ReduceFloatIs<Args0, X, Y, Z, (), Y, (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<FloatIsOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_float_is::<Args0, U, V, W, X, Y, Z>(
            this, args, args_2, args_3,
        )
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<
        Args0,
        ReduceFrameStateContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceFrameState<Args0, X, Y, Z, (), Y, (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<FrameStateOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_frame_state_op_index::<
            Args0,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith7Args<ReduceLoadContinuation<ValueNumberingReducer<T>>, U, V, W, X, Y, Z>
    for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceLoadWithArgs<X, Y, Z, (), Y, (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<LoadOp>,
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
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_load_op_index::<U, V, W, X, Y, Z>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<ValueNumberingReducer<T>>, U, V, W, X, Y, Z>
    for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceMajorGcForCompilerTesting<OpIndex, X, Y, (), (), (), (), Z, Z, ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<MajorGCForCompilerTestingOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_major_gc_for_compiler_testing::<
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith4Args<Args0, ReduceTaggedBitcastContinuation<ValueNumberingReducer<T>>, U, V, W, X, Y, Z>
    for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceTaggedBitcast<Args0, X, Y, Z, (), Y, (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<TaggedBitcastOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_tagged_bitcast::<Args0, U, V, W, X, Y, Z>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
        OpIndex,
        ReduceSimd128LoadTransformContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceSimd128LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<Simd128LoadTransformOp>,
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
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_simd128_load_transform_op_index::<
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
        ReduceSimd128MoveLaneContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceSimd128MoveLane<X, Y, Z, (), Y, (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<Simd128MoveLaneOp>,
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
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_simd128_move_lane_op_index::<U, V, W, X, Y, Z>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
        OpIndex,
        ReduceSimd256LoadTransformContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + duplication_optimization_reducer::Get + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceSimd256LoadTransform<OpIndex, X, Y, Z, (), Y, Y, (), (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<Simd256LoadTransformOp>,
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
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_simd256_load_transform_op_index::<
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith3ArgsOpIndex<Args0, ReduceWord64Add3Continuation<ValueNumberingReducer<T>>, U, V, W, X, Y, Z>
    for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceWord64Add3<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<Word64Add3Op>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Args0, args_2: Args0, args_3: Args0) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_word64_add3::<Args0, U, V, W, X, Y, Z>(
            this, args, args_2, args_3,
        )
    }
}

impl<Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceOperationWith5ArgsOpIndex<
        Args0,
        ReduceWord64AddSub128BinopContinuation<ValueNumberingReducer<T>>,
        U,
        V,
        W,
        X,
        Y,
        Z,
    > for EmitProjectionReducer<ValueNumberingReducer<T>>
where
    U: OutputGraph + PhaseZone + CurrentBlock,
    ValueNumberingReducer<T>: value_numbering_reducer::Asm<U>,
    V: ReduceWord64AddSub128Binop<Args0, X, Y, Z, (), Y, Y, (), (), (), ()>,
    W: RemoveLast,
    Self: Asm<U> + WrapInTupleIfNeeded<Word64AddSub128BinopOp>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        EmitProjectionReducer::<ValueNumberingReducer<T>>::reduce_operation_word64_add_sub128_binop::<
            Args0,
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy> GraphEmitter<StackBottom<T, U>> {
    #[inline]
    pub unsafe fn reduce_input_graph_branch_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BranchOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith4ArgsOpIndexBlock<index::V<Word32>, ReduceBranchContinuation<X>, Z, T2>,
    {
        GraphVisitor::<V>::assemble_output_graph_branch_branch_op_3::<W, T, X, Y, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_frame_state_2<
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
        op: *const FrameStateOp,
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
        GraphVisitor::<V>::assemble_output_graph_frame_state_frame_state_op_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_get_continuation_preserved_embedder_data_op_index<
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
        op: *const GetContinuationPreservedEmbedderDataOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_get_continuation_preserved_embedder_data_get_continuation_preserved_embedder_data_op::<T, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GotoOp,
    ) -> OpIndex
    where
        T: InputGraph + duplication_optimization_reducer::Get + OutputGraph,
        W: copying_phase::FixLoopPhi<X>,
        UniformReducerAdapter<Y>: ReduceGoto_2<Z, T2>,
    {
        GraphVisitor::<V>::assemble_output_graph_goto::<T, W, X, Y, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_3<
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
        op: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<X>, Y, Z, T2_2, T2, T2_3, T2_4>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_3::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register_2<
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
        op: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        Y: ReduceOperation<ReduceLoadRootRegisterContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_root_register_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_2<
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
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_major_gc_for_compiler_testing_2::<T, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple_2<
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
        op: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        Y: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<X>, Z, T2_5, T2_6, T2_3, T2_4, T2_7>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_make_tuple_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_rtt_canon_2<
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
        op: *const RttCanonOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith2ArgsFixedArray<OpIndex, ReduceRttCanonContinuation<X>, Z, T2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_rtt_canon_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform_2<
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
        op: *const Simd128LoadTransformOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd128_load_transform_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane_2<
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
        op: *const Simd128MoveLaneOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd128_move_lane_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform_2<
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
        op: *const Simd256LoadTransformOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd256_load_transform_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_tagged_bitcast_3<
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
        op: *const TaggedBitcastOp,
    ) -> OpIndex
    where
        Y: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<X>, Z, T2, T2_3, T2_4, T2_5, T2_6>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_tagged_bitcast_3::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3_2<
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
        op: *const Word64Add3Op,
    ) -> OpIndex
    where
        Y: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<X>, T2_3, T2, T2_4, T2_8, T2_6, T2_7>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word64_add3_2::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_3<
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
        op: *const Word64AddSub128BinopOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word64_add_sub128_binop_3::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BranchOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith4ArgsOpIndexBlock<index::V<Word32>, ReduceBranchContinuation<W>, Y, Z>,
    {
        GraphVisitor::<V>::assemble_output_graph_branch_branch_op_2::<W, T, X, Y, Z>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsEagerFrameState<
                OpIndex,
                OpIndex,
                ReduceChangeOrDeoptContinuation<W>,
                Y,
                Z,
                T2,
                (),
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_change_or_deopt::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_untagged_to_js_primitive<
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
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsJsPrimitiveKind<
                OpIndex,
                ReduceConvertUntaggedToJSPrimitiveContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_convert_untagged_to_js_primitive::<T, W, X, Y, Z, T2, T2_2>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt<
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
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsWord<
                OpIndex,
                OpIndex,
                ReduceConvertWordToSmiOrDeoptContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_convert_word_to_smi_or_deopt::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_generic_unop<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsObjectLazyFrameState<
                OpIndex,
                OpIndex,
                OpIndex,
                ReduceGenericUnopContinuation<W>,
                Y,
                Y,
                Z,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_generic_unop::<T, W, X, Y, Z>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
        X: ReduceOperationWith7Args<ReduceLoadContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_2::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_data_view_element<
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
        op: *const LoadDataViewElementOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsObject<
                OpIndex,
                OpIndex,
                OpIndex,
                ReduceLoadDataViewElementContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_data_view_element::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_root_register<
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
        op: *const LoadRootRegisterOp,
    ) -> OpIndex
    where
        X: ReduceOperation<ReduceLoadRootRegisterContinuation<W>, Y, Z, T2, T2_2, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_root_register::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_load_trusted_pointer<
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
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                OpIndex,
                OpIndex,
                ReduceLoadTrustedPointerContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_load_trusted_pointer::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_make_tuple<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        X: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_make_tuple::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_load_transform<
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
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2,
                T2_3,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd128_load_transform::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd128_move_lane<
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
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
                ReduceSimd128MoveLaneContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd128_move_lane::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_simd256_load_transform<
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
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<W>,
                T2_2,
                Z,
                T2,
                T2_3,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_simd256_load_transform::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_string_to_case_intl<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind<
                OpIndex,
                OpIndex,
                OpIndex,
                ReduceStringToCaseIntlContinuation<W>,
                Y,
                Y,
                Z,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_string_to_case_intl::<
            T,
            W,
            X,
            Y,
            Z,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_to_number_or_numeric<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion<
                OpIndex,
                OpIndex,
                OpIndex,
                ReduceToNumberOrNumericContinuation<W>,
                Y,
                Y,
                Z,
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_to_number_or_numeric::<
            T,
            W,
            X,
            Y,
            Z,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word32_pair_binop<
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
        op: *const Word32PairBinopOp,
    ) -> OpIndex
    where
        X: ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<
                OpIndex,
                ReduceWord32PairBinopContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word32_pair_binop::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add3<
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
        op: *const Word64Add3Op,
    ) -> OpIndex
    where
        X: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<W>, T2_2, Z, T2, T2_3, (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word64_add3::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_2<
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
        op: *const Word64AddSub128BinopOp,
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
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word64_add_sub128_binop_2::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_op_index<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<Self>>>>:
            ReduceChange<(), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_change_change_op::<T, U>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store_3<V: Copy>(this: *mut Self, ig_index: OpIndex, op: *const StoreOp) -> OpIndex
    where
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<Self>>>>:
            ReduceStore<index::V<None_>, (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_store_store_op_4::<T, U>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop_op_index<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex
    where
        W: ReduceWordBinop<(), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler_2<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word_binop_word_binop_op::<
            T,
            W,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<W>: ReduceChange<X, Y>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_change::<T, W, X, Y>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_major_gc_for_compiler_testing_3<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex
    where
        MemoryOptimizationReducer<W>:
            ReduceMajorGcForCompilerTesting<index::V<None_>, (), (), (), (), (), (), (), (), ()>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_major_gc_for_compiler_testing_3::<T, W>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex
    where
        MachineOptimizationReducer<W>: ReduceStore<index::V<None_>, X, Y, Z>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_store::<T, W, X, Y, Z>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        EmitProjectionReducer<X>: ReduceOperationWith5ArgsOpIndex<
                index::V<Word64>,
                ReduceWord64AddSub128BinopContinuation<X>,
                Y,
                Z,
                T2,
                (),
                (),
                (),
            > + ReduceOperationWith3ArgsOpIndex<index::V<Word64>, ReduceWord64Add3Continuation<X>, Y, Z, T2, (), (), ()>,
        T: GeneratingUnreachableOperations,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word64_add_sub128_binop::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            U,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_binop<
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
        op: *const WordBinopOp,
    ) -> OpIndex
    where
        W: ReduceWordBinop<X, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word_binop::<
            T,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word_unary<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T> + operations::Map,
        EmitProjectionReducer<X>: ReduceOperationWith3ArgsWord<index::V<Word>, ReduceWordUnaryContinuation<X>, Y, Z, T2, Z, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<X>, Z, Y>,
        T: GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<Self>>: Word32Constant,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_word_unary::<
            T,
            W,
            X,
            Y,
            Z,
            T2,
            U,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GotoOp,
    ) -> OpIndex
    where
        T: InputGraph + OutputGraph + duplication_optimization_reducer::Get,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        GraphVisitor::<V>::assemble_output_graph_goto_goto_op_3::<T, U, W, X, Y, Z>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_catch_block_begin_2<V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
        T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<Self>>: PhiOpIndex<(), (), ()>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_catch_block_begin_catch_block_begin_op::<T, U>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_change_or_deopt_3<V: Copy, W: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex
    where
        W: ReduceChangeOrDeopt,
        OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
    {
        OutputGraphAssembler::<GraphVisitor<V>, VariableReducer<V>>::assemble_output_graph_change_or_deopt_3::<T, W>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }
}

impl<T: Copy> GraphEmitter<StackBottom<T, List1GraphEmitter>> {
    #[inline]
    pub unsafe fn reduce_input_graph_change_4<U: Copy, V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex
    where
        EmitProjectionReducer<V>: ReduceOperationWith5Args_2<
                OpIndex,
                RegisterRepresentation,
                RegisterRepresentation,
                ReduceChangeContinuation_2<V>,
            >,
        OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler_2<T>,
    {
        OutputGraphAssembler::<GraphVisitor<U>, VariableReducer<U>>::assemble_output_graph_change_4::<T, V>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            op,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_word64_add_sub128_binop_4<U: Copy, V: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex
    where
        EmitProjectionReducer<V>:
            ReduceOperationWith5ArgsOpIndex_2<OpIndex, ReduceWord64AddSub128BinopContinuation_2<V>>,
        OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler_2<T>,
    {
        OutputGraphAssembler::<GraphVisitor<U>, VariableReducer<U>>::assemble_output_graph_word64_add_sub128_binop_4::<
            T,
            V,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceFrameState<ConstVector<OpIndex>, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_frame_state_2::<V>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceLoadWithArgs<V, (), (), (), (), (), (), ()> for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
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
        GraphEmitter::<StackBottom<T, U>>::reduce_load_2::<V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_tagged_bitcast_args::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<index::V<Untagged>, V, (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: index::V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_convert_untagged_to_js_primitive_untagged::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> uniform_reducer_adapter::ReduceFloatIs<index::V<Float>, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_float_is(
        this: *mut Self,
        args: index::V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_float_is_float::<V>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceMajorGcForCompilerTesting<OpIndex, V, (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_major_gc_for_compiler_testing::<V>(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceTaggedBitcast<index::V<Any>, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        args: index::V<Any>,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_tagged_bitcast_args_any::<V>(this, args, args_2, args_3, args_4)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    uniform_reducer_adapter::ReduceConvertUntaggedToJsPrimitive<OpIndex, V, (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_convert_untagged_to_js_primitive::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> uniform_reducer_adapter::ReduceFloatIs<OpIndex, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_float_is(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_float_is::<V>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceFrameState<Vector<OpIndex>, V, (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_frame_state(
        this: *mut Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_frame_state_3::<V>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy> ReduceInputGraphGoto<V, W, X, Y, Z, T2>
    for GraphEmitter<StackBottom<T, U>>
where
    T: InputGraph + duplication_optimization_reducer::Get + OutputGraph,
    W: copying_phase::FixLoopPhi<X>,
    UniformReducerAdapter<Y>: ReduceGoto_2<Z, T2>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: OpIndex, op: *const GotoOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_goto::<V, W, X, Y, Z, T2>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceSimd128LoadTransform<OpIndex, V, (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_simd128_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_simd128_load_transform::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceSimd128MoveLane<V, (), (), (), (), (), (), ()> for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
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
        GraphEmitter::<StackBottom<T, U>>::reduce_simd128_move_lane::<V>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceSimd256LoadTransform<OpIndex, V, (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_simd256_load_transform(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_simd256_load_transform::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceWord64Add3<OpIndex, V, (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_word64_add3(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_word64_add3::<V>(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_word64_add_sub128_binop::<V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraphChangeOrDeoptWithOperation<V, W, X, Y, Z, T2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsEagerFrameState<
            OpIndex,
            OpIndex,
            ReduceChangeOrDeoptContinuation<W>,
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
    unsafe fn reduce_input_graph_change_or_deopt(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_change_or_deopt::<V, W, X, Y, Z, T2>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphConvertUntaggedToJsPrimitiveWithOperation<V, W, X, Y, Z, T2, T2_2>
    for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsJsPrimitiveKind<
            OpIndex,
            ReduceConvertUntaggedToJSPrimitiveContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_convert_untagged_to_js_primitive(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_convert_untagged_to_js_primitive::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphConvertWordToSmiOrDeoptWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsWord<
            OpIndex,
            OpIndex,
            ReduceConvertWordToSmiOrDeoptContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_convert_word_to_smi_or_deopt(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_convert_word_to_smi_or_deopt::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy> ReduceInputGraphGenericUnop<U, ()> for GraphEmitter<StackBottom<T, List1_2>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>>:
        Asm<T> + WrapInTupleIfNeeded<DidntThrowOp>,
    OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_generic_unop(this: *mut Self, ig_index: OpIndex, op: *const GenericUnopOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, List1_2>>::reduce_input_graph_generic_unop::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            >,
            GraphEmitter<StackBottom<T, List1_2>>,
            T,
        >(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphLoadDataViewElementWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsObject<
            OpIndex,
            OpIndex,
            OpIndex,
            ReduceLoadDataViewElementContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_load_data_view_element(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_data_view_element::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphLoadRootRegisterWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperation<ReduceLoadRootRegisterContinuation<W>, Y, Z, T2, T2_2, (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_load_root_register(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_root_register::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphLoadTrustedPointerWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsOpIndexLoadOpKind<
            OpIndex,
            OpIndex,
            ReduceLoadTrustedPointerContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_load_trusted_pointer(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_load_trusted_pointer::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphMakeTupleWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T>,
    X: ReduceOperationWithArgs<Vector<OpIndex>, ReduceMakeTupleContinuation<W>, Y, Z, T2, T2_2, (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_make_tuple(this: *mut Self, ig_index: OpIndex, op: *const MakeTupleOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_make_tuple::<V, W, X, Y, Z, T2, T2_2>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraphSimd128LoadTransformWithOperation<V, W, X, Y, Z, T2, T2_2, T2_3> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
            OpIndex,
            ReduceSimd128LoadTransformContinuation<W>,
            T2_2,
            Z,
            T2,
            T2_3,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_simd128_load_transform(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd128_load_transform::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphSimd128MoveLaneWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
            ReduceSimd128MoveLaneContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_simd128_move_lane(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd128_move_lane::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraphSimd256LoadTransformWithOperation<V, W, X, Y, Z, T2, T2_2, T2_3> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
            OpIndex,
            ReduceSimd256LoadTransformContinuation<W>,
            T2_2,
            Z,
            T2,
            T2_3,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_simd256_load_transform(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_simd256_load_transform::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy> ReduceInputGraphStringToCaseIntl<U, ()> for GraphEmitter<StackBottom<T, List1_2>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>>:
        Asm<T> + WrapInTupleIfNeeded<DidntThrowOp>,
    OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_string_to_case_intl(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, List1_2>>::reduce_input_graph_string_to_case_intl::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            >,
            GraphEmitter<StackBottom<T, List1_2>>,
            T,
        >(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy> ReduceInputGraphToNumberOrNumeric<U, ()> for GraphEmitter<StackBottom<T, List1_2>>
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + CurrentCatchBlock
        + EffectHandlersForNextCall
        + NewBlock
        + CurrentBlock
        + AddPredecessor
        + BindReachable,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<Self>>>>:
        Asm<T> + WrapInTupleIfNeeded<DidntThrowOp>,
    OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_to_number_or_numeric(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, List1_2>>::reduce_input_graph_to_number_or_numeric::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            >,
            GraphEmitter<StackBottom<T, List1_2>>,
            T,
        >(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReduceInputGraphWord32PairBinopWithOperation<V, W, X, Y, Z, T2, T2_2> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<
            OpIndex,
            ReduceWord32PairBinopContinuation<W>,
            Y,
            Z,
            T2,
            T2_2,
            (),
            (),
        >,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word32_pair_binop(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word32_pair_binop::<V, W, X, Y, Z, T2, T2_2>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ReduceInputGraphWord64Add3WithOperation<V, W, X, Y, Z, T2, T2_2, T2_3> for GraphEmitter<StackBottom<T, U>>
where
    X: ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<W>, T2_2, Z, T2, T2_3, (), ()>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word64_add3(this: *mut Self, ig_index: OpIndex, op: *const Word64Add3Op) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word64_add3::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceInputGraphChange<U, V> for GraphEmitter<StackBottom<T, List1GraphEmitter>>
where
    EmitProjectionReducer<V>: ReduceOperationWith5Args_2<
            OpIndex,
            RegisterRepresentation,
            RegisterRepresentation,
            ReduceChangeContinuation_2<V>,
        >,
    OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler_2<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, op: *const ChangeOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, List1GraphEmitter>>::reduce_input_graph_change_4::<U, V>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceInputGraphWord64AddSub128Binop<U, V>
    for GraphEmitter<StackBottom<T, List1GraphEmitter>>
where
    EmitProjectionReducer<V>: ReduceOperationWith5ArgsOpIndex_2<OpIndex, ReduceWord64AddSub128BinopContinuation_2<V>>,
    OutputGraphAssembler<GraphVisitor<U>, VariableReducer<U>>: operations::Map + Assembler_2<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word64_add_sub128_binop(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, List1GraphEmitter>>::reduce_input_graph_word64_add_sub128_binop_4::<U, V>(
            this, ig_index, op,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ReduceInputGraphChange_2<V, W, X, Y, (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    MachineOptimizationReducer<W>: ReduceChange<X, Y>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_change(this: *mut Self, ig_index: OpIndex, op: *const ChangeOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_change::<V, W, X, Y>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ReduceInputGraphStore_2<V, W, X, Y, Z, (), (), (), ()> for GraphEmitter<StackBottom<T, U>>
where
    MachineOptimizationReducer<W>: ReduceStore<index::V<None_>, X, Y, Z>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: OpIndex, op: *const StoreOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_store::<V, W, X, Y, Z>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraphWord64AddSub128Binop_2<V, W, X, Y, Z, T2, (), (), (), ()> for GraphEmitter<StackBottom<T, U>>
where
    EmitProjectionReducer<X>: ReduceOperationWith5ArgsOpIndex<
            index::V<Word64>,
            ReduceWord64AddSub128BinopContinuation<X>,
            Y,
            Z,
            T2,
            (),
            (),
            (),
        > + ReduceOperationWith3ArgsOpIndex<index::V<Word64>, ReduceWord64Add3Continuation<X>, Y, Z, T2, (), (), ()>,
    T: GeneratingUnreachableOperations,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word64_add_sub128_binop(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word64_add_sub128_binop::<V, W, X, Y, Z, T2>(
            this, ig_index, op,
        )
    }
}

impl<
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
> ReduceInputGraphWordBinop_2<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7> for GraphEmitter<StackBottom<T, U>>
where
    W: ReduceWordBinop<X, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>,
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: operations::Map + Assembler<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word_binop(this: *mut Self, ig_index: OpIndex, op: *const WordBinopOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word_binop::<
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
        >(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ReduceInputGraphWordUnary_2<V, W, X, Y, Z, T2, (), (), ()> for GraphEmitter<StackBottom<T, U>>
where
    OutputGraphAssembler<GraphVisitor<V>, VariableReducer<V>>: Assembler<T> + operations::Map,
    EmitProjectionReducer<X>: ReduceOperationWith3ArgsWord<index::V<Word>, ReduceWordUnaryContinuation<X>, Y, Z, T2, Z, (), ()>
        + ReduceOperationWith2Args<usize, ReduceConstantContinuation<X>, Z, Y>,
    T: GeneratingUnreachableOperations,
    AssemblerOpInterface<ReducerBase<Self>>: Word32Constant,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_word_unary(this: *mut Self, ig_index: OpIndex, op: *const WordUnaryOp) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_input_graph_word_unary::<V, W, X, Y, Z, T2>(this, ig_index, op)
    }
}

impl<T: Copy, U: Copy> ReduceWord64Add3<V<Word64>, (), (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
{
    #[inline(always)]
    unsafe fn reduce_word64_add3(this: *mut Self, args: V<Word64>, args_2: V<Word64>, args_3: V<Word64>) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_word64_add3_word64(this, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy> ReduceWord64AddSub128Binop<V<Word64>, (), (), (), (), (), (), (), (), (), ()>
    for GraphEmitter<StackBottom<T, U>>
where
    T: OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<T, U>>::reduce_word64_add_sub128_binop_word64(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

rt::forward!(GraphEmitter<StackBottom<AssemblerWasmRevecReducer, List1GraphEmitter>> as ReduceSimd256LoadTransform<V<Word64>, (), (), (), (), (), (), (), (), (), ()>: reduce_simd256_load_transform(this: *mut Self, args: V<Word64>, args_2: V<Word64>, args_3: LoadOpKind, args_4: Simd256LoadTransformOpTransformKind, args_5: i32) -> OpIndex = GraphEmitter::<StackBottom<AssemblerWasmRevecReducer, List1GraphEmitter>>::reduce_simd256_load_transform_word64);

rt::forward!(GraphEmitter<StackBottom<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase>> as ReduceSimd128LoadTransform<V<Word64>, (), (), (), (), (), (), (), (), (), ()>: reduce_simd128_load_transform(this: *mut Self, args: V<Word64>, args_2: V<Word64>, args_3: LoadOpKind, args_4: Simd128LoadTransformOpTransformKind, args_5: i32) -> OpIndex = GraphEmitter::<StackBottom<AssemblerDataViewLoweringReducerVariableReducer, List1ReducerBase>>::reduce_simd128_load_transform_word64);

impl<T: Copy, U: Copy, V: Copy> ReduceGoto<V, (), (), ()> for ReducerBase<GraphEmitter<StackBottom<T, U>>>
where
    T: CurrentBlock + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    V: GetSourcePositionFor,
{
    #[inline(always)]
    unsafe fn reduce_goto(this: *mut Self, destination: *mut Block, is_backedge: bool) -> index::V<None_> {
        ReducerBase::<GraphEmitter<StackBottom<T, U>>>::reduce_goto_2::<V>(this, destination, is_backedge)
    }
}

impl<T: Copy, U: Copy> AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> {
    #[inline]
    pub unsafe fn int_add_check_overflow<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWord<index::V<Word>, ReduceOverflowCheckedBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWithArgs<ConstVector<index::V<Any>>, ReduceMakeTupleContinuation<W>, Y, Z, T2, X, (), ()>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Tuple<Word, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_word::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
        >(
            this, left, right, OverflowCheckedBinopOpKind::SignedAdd, rep
        ))
    }

    #[inline]
    pub unsafe fn int32_add_check_overflow_2<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32Pair>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<ConstantOp>
            + WrapInTupleIfNeeded<MakeTupleOp>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>> + Resolve<Word32, u32>,
    {
        index::V::<Word32Pair>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_v::<32, V, W>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedAdd,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn int_sub_check_overflow<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWord<index::V<Word>, ReduceOverflowCheckedBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWithArgs<ConstVector<index::V<Any>>, ReduceMakeTupleContinuation<W>, Y, Z, T2, X, (), ()>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Tuple<Word, Word32>>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_word::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
        >(
            this, left, right, OverflowCheckedBinopOpKind::SignedSub, rep
        ))
    }

    #[inline]
    pub unsafe fn int32_mul_check_overflow_word32<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32Pair>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<ConstantOp>
            + WrapInTupleIfNeeded<MakeTupleOp>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>> + Resolve<Word32, u32>,
    {
        index::V::<Word32Pair>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args_v::<32, V, W>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedMul,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn float_add_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        this: *mut Self,
        left: index::V<Float>,
        right: index::V<Float>,
        rep: FloatRepresentation,
    ) -> index::V<Float>
    where
        T: GeneratingUnreachableOperations + Bind + NewBlock + CurrentBlock,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsFloat<index::V<Float>, ReduceFloatBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>,
        Z: ReduceFloatUnary<T2_2, T2_3>,
        Self: Goto + Branch + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        index::V::<Float>::from_op_index(Self::reduce_if_reachable_float_binop_float::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            this,
            left,
            right,
            FloatBinopOpKind::Add,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn float_mul_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        this: *mut Self,
        left: index::V<Float>,
        right: index::V<Float>,
        rep: FloatRepresentation,
    ) -> index::V<Float>
    where
        T: GeneratingUnreachableOperations + Bind + NewBlock + CurrentBlock,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsFloat<index::V<Float>, ReduceFloatBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>,
        Z: ReduceFloatUnary<T2_2, T2_3>,
        Self: Goto + Branch + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        index::V::<Float>::from_op_index(Self::reduce_if_reachable_float_binop_float::<V, W, X, Y, Z, T2, T2_2, T2_3>(
            this,
            left,
            right,
            FloatBinopOpKind::Mul,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        Self: Resolve<Word32, u32> + Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_4(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        Self: ReduceIfReachableShift<Word, V<Word>> + Resolve<Word32, u32>,
    {
        V::<Word>::from_op_index(<Self as ReduceIfReachableShift<Word, V<Word>>>::reduce_if_reachable_shift(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_3(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_3::<Word>(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_arithmetic_shift_out_zeros<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        Self: Resolve<Word32, u32> + Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_arithmetic_shift_out_zeros_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_arithmetic_shift_out_zeros_2<
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v_2::<32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_arithmetic_shift_out_zeros_3(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_3::<Word32>(
            this,
            Self::resolve_word32_word32(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_arithmetic<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_arithmetic_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_arithmetic<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<ShiftOp>
            + WrapInTupleIfNeeded<UnreachableOp>
            + WrapInTupleIfNeeded<ConstantOp>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            32,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            W,
        >(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_arithmetic_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word32>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                W,
                X,
                Y,
                Z,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v::<
            Word32,
            V,
            EmitProjectionReducer<V>,
            W,
            X,
            Y,
            Z,
        >(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_logical_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        Self: ReduceIfReachableShift<Word, V<Word>> + Resolve<Word32, u32>,
    {
        V::<Word>::from_op_index(<Self as ReduceIfReachableShift<Word, V<Word>>>::reduce_if_reachable_shift(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_logical<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_logical_3(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_right_logical_4(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_3::<Word>(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_logical_2(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>
    where
        Self: ReduceIfReachableShift<Word32, V<Word32>> + Resolve<Word32, u32>,
    {
        V::<Word32>::from_op_index(<Self as ReduceIfReachableShift<Word32, V<Word32>>>::reduce_if_reachable_shift(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_logical<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v_2::<32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word64_shift_right_logical_2<V: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<ShiftOp>
            + WrapInTupleIfNeeded<UnreachableOp>
            + WrapInTupleIfNeeded<ConstantOp>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            64,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            GraphEmitter<StackBottom<T, U>>,
        >(
            this,
            Self::resolve_word64::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                GraphEmitter<StackBottom<T, U>>,
                T,
            >(this, &raw const left),
            Self::resolve_word32(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word_ptr_shift_right_logical<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<ShiftOp>
            + WrapInTupleIfNeeded<UnreachableOp>
            + WrapInTupleIfNeeded<ConstantOp>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            64,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            W,
        >(
            this,
            Self::resolve_word64::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                W,
                T,
            >(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn shift_left_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        Self: ReduceIfReachableShift<Word, V<Word>> + Resolve<Word32, u32>,
    {
        V::<Word>::from_op_index(<Self as ReduceIfReachableShift<Word, V<Word>>>::reduce_if_reachable_shift(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_left<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        Self: Resolve<Word32, u32> + Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_left_2_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn shift_left_4(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_3::<Word>(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_left_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v_2::<32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_left_2(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_3::<Word32>(
            this,
            Self::resolve_word32_word32(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word64_shift_left<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4ArgsWordWord32<
                index::V<Word64>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                (),
                (),
                (),
                (),
                (),
                (),
            > + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v::<Word64, V, W, (), (), (), ()>(
            this,
            Self::resolve_word64::<V, W, (), ()>(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word_ptr_shift_left_2(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_3::<Word64>(
            this,
            Self::resolve_word64_word64(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word_ptr_shift_left_3<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                W,
                X,
                Y,
                X,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<V>, W, X, X, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, X, W>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            64,
            EmitProjectionReducer<V>,
            V,
            W,
            X,
            Y,
            X,
        >(
            this,
            Self::resolve_word64::<V, EmitProjectionReducer<V>, X, W>(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::ShiftLeft,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn rotate_right<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        index::V::<Word>::from_op_index(Self::reduce_if_reachable_shift_2::<V, W, X, Y, Z, T2>(
            this,
            left,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::RotateRight,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn rotate_right_2(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceShift<(), ()>,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp>,
    {
        V::<Word>::from_op_index(Self::reduce_if_reachable_shift_word(
            this,
            left,
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::RotateRight,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn word32_rotate_right<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4ArgsWordWord32<
                index::V<Word32>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v::<Word32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::RotateRight,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word64_rotate_right<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4ArgsWordWord32<
                index::V<Word64>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                (),
                (),
                (),
                (),
                (),
                (),
            > + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v::<Word64, V, W, (), (), (), ()>(
            this,
            Self::resolve_word64::<V, W, (), ()>(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::RotateRight,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_rotate_left<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4ArgsWordWord32<
                index::V<Word32>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_v::<Word32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::RotateLeft,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word64_rotate_left<V: Copy, W: Copy>(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word64>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4ArgsWordWord32<
                index::V<Word64>,
                index::V<Word32>,
                ReduceShiftContinuation<V>,
                (),
                (),
                (),
                (),
                (),
                (),
            > + ReduceOperationWith2Args<usize, ReduceConstantContinuation<V>, (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v::<Word64, V, W, (), (), (), ()>(
            this,
            Self::resolve_word64::<V, W, (), ()>(this, &raw const left),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const right),
            ShiftOpKind::RotateLeft,
            index::V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_reverse_bytes<V: Copy, W: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        Self: ReduceIfReachableWordUnary<32, index::V<Word32>, V, W, (), (), (), ()> + Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(<Self as ReduceIfReachableWordUnary<
            32,
            index::V<Word32>,
            V,
            W,
            (),
            (),
            (),
            (),
        >>::reduce_if_reachable_word_unary(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            WordUnaryOpKind::ReverseBytes,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_count_trailing_zeros<V: Copy, W: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsWord<index::V<Word32>, ReduceWordUnaryContinuation<V>, (), (), (), (), (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_word_unary::<32, V, W, (), (), (), ()>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            WordUnaryOpKind::CountTrailingZeros,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_pop_count<V: Copy, W: Copy>(this: *mut Self, input: ConstOrV<Word32, u32>) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsWord<index::V<Word32>, ReduceWordUnaryContinuation<V>, (), (), (), (), (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_word_unary::<32, V, W, (), (), (), ()>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            WordUnaryOpKind::PopCount,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_sign_extend8<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsWord<index::V<Word32>, ReduceWordUnaryContinuation<V>, X, Y, Z, T2, (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_word_unary::<32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            WordUnaryOpKind::SignExtend8,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_sign_extend16<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsWord<index::V<Word32>, ReduceWordUnaryContinuation<V>, X, Y, Z, T2, (), ()>,
        Self: Resolve<Word32, u32>,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_word_unary::<32, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            WordUnaryOpKind::SignExtend16,
            index::V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_signed_add_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        Self: WordBinopDeoptOnOverflow + Resolve<Word32, u32>,
    {
        <Self as WordBinopDeoptOnOverflow>::word_binop_deopt_on_overflow(
            this,
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const left)),
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::SignedAdd,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn word32_signed_sub_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        Self: WordBinopDeoptOnOverflow + Resolve<Word32, u32>,
    {
        <Self as WordBinopDeoptOnOverflow>::word_binop_deopt_on_overflow(
            this,
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const left)),
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::SignedSub,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn word32_signed_mul_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        Self: WordBinopDeoptOnOverflow + Resolve<Word32, u32>,
    {
        <Self as WordBinopDeoptOnOverflow>::word_binop_deopt_on_overflow(
            this,
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const left)),
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::SignedMul,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn word32_signed_div_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        Self: WordBinopDeoptOnOverflow + Resolve<Word32, u32>,
    {
        <Self as WordBinopDeoptOnOverflow>::word_binop_deopt_on_overflow(
            this,
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const left)),
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::SignedDiv,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn word32_signed_mod_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        Self: WordBinopDeoptOnOverflow + Resolve<Word32, u32>,
    {
        <Self as WordBinopDeoptOnOverflow>::word_binop_deopt_on_overflow(
            this,
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const left)),
            V::<Word>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::SignedMod,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn bitcast_smi_to_word32_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Smi>,
    ) -> index::V<Word32>
    where
        Self: TaggedBitcast<V, W, X, Y, Z, T2>,
    {
        index::V::<Word32>::from_op_index(<Self as TaggedBitcast<V, W, X, Y, Z, T2>>::tagged_bitcast(
            this,
            input.base,
            index::V::<Smi>::REP,
            index::V::<Word32>::REP.base,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word_ptr_to_smi_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Word64>,
    ) -> index::V<Smi>
    where
        Self: TaggedBitcast<V, W, X, Y, Z, T2>,
    {
        index::V::<Smi>::from_op_index(<Self as TaggedBitcast<V, W, X, Y, Z, T2>>::tagged_bitcast(
            this,
            input.base,
            index::V::<Word64>::REP.base,
            index::V::<Smi>::REP,
            TaggedBitcastOpKind::Smi,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_heap_object_to_word_ptr_2<V: Copy, W: Copy>(
        this: *mut Self,
        input: index::V<HeapObject>,
    ) -> index::V<Word64>
    where
        Self: TaggedBitcast<V, W, (), (), (), ()>,
    {
        index::V::<Word64>::from_op_index(<Self as TaggedBitcast<V, W, (), (), (), ()>>::tagged_bitcast(
            this,
            input.base,
            index::V::<HeapObject>::REP,
            index::V::<Word64>::REP.base,
            TaggedBitcastOpKind::HeapObject,
        ))
    }

    #[inline]
    pub unsafe fn bitcast_word32_to_smi_word32_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Word32>,
    ) -> index::V<Smi>
    where
        Self: TaggedBitcast<V, W, X, Y, Z, T2>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Resolve<Word32, u32>,
    {
        Self::bitcast_word_ptr_to_smi_2::<V, W, X, Y, Z, T2>(this, Self::change_uint32_to_uint_ptr(this, input))
    }

    #[inline]
    pub unsafe fn float_is_wasm_lowering_reducer<V: Copy>(
        this: *mut Self,
        input: index::V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceFloatIs,
    {
        index::V::<Word32>::from_op_index(Self::reduce_if_reachable_float_is_assembler::<V>(this, input, kind, rep))
    }

    #[inline]
    pub unsafe fn float64_is<V: Copy>(this: *mut Self, input: index::V<Float64>, kind: NumericKind) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceFloatIs,
    {
        Self::float_is_wasm_lowering_reducer::<V>(
            this,
            index::V::<Float>::from_v::<Float64>(input),
            kind,
            FloatRepresentation::float64(),
        )
    }

    #[inline]
    pub unsafe fn float64_is_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Float64>,
        kind: NumericKind,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsNumericKind<index::V<Float>, ReduceFloatIsContinuation<V>, X, Y, Z, T2, (), ()>,
    {
        Self::float_is::<V, W, X, Y, Z, T2>(
            this,
            index::V::<Float>::from_v::<Float64>(input),
            kind,
            FloatRepresentation::float64(),
        )
    }

    #[inline]
    pub unsafe fn float64_is_nan<V: Copy>(this: *mut Self, input: index::V<Float64>) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceFloatIs,
    {
        Self::float64_is::<V>(this, input, NumericKind::NaN)
    }

    #[inline]
    pub unsafe fn convert_untagged_to_js_primitive_untagged<V: Copy>(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> index::V<JSPrimitive>
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceConvertUntaggedToJsPrimitive,
    {
        index::V::from_op_index(Self::reduce_if_reachable_convert_untagged_to_js_primitive_assembler::<V>(
            this,
            input,
            kind,
            input_rep,
            input_interpretation,
            minus_zero_mode,
        ))
    }

    #[inline]
    pub unsafe fn convert_untagged_to_js_primitive<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> index::V<JSPrimitive>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith5ArgsJsPrimitiveKind<
                index::V<Untagged>,
                ReduceConvertUntaggedToJSPrimitiveContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
    {
        index::V::from_op_index(Self::reduce_if_reachable_convert_untagged_to_js_primitive_2::<V, W, X, Y, Z, T2>(
            this,
            input,
            kind,
            input_rep,
            input_interpretation,
            minus_zero_mode,
        ))
    }

    #[inline]
    pub unsafe fn convert_int32_to_heap_number<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Word32>,
    ) -> index::V<HeapNumber>
    where
        Self: ConvertUntaggedToJsPrimitive<V, W, X, Y, Z, T2>,
    {
        index::V::cast::<JSPrimitive>(
            <Self as ConvertUntaggedToJsPrimitive<V, W, X, Y, Z, T2>>::convert_untagged_to_js_primitive(
                this,
                index::V::<Untagged>::from_v::<Word32>(input),
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                RegisterRepresentation::word32(),
                ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                CheckForMinusZeroMode::DontCheckForMinusZero,
            ),
        )
    }

    #[inline]
    pub unsafe fn convert_int32_to_number<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Word32>,
    ) -> index::V<Number>
    where
        Self: ConvertUntaggedToJsPrimitive<V, W, X, Y, Z, T2>,
    {
        index::V::cast::<JSPrimitive>(
            <Self as ConvertUntaggedToJsPrimitive<V, W, X, Y, Z, T2>>::convert_untagged_to_js_primitive(
                this,
                index::V::<Untagged>::from_v::<Word32>(input),
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                RegisterRepresentation::word32(),
                ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                CheckForMinusZeroMode::DontCheckForMinusZero,
            ),
        )
    }

    #[inline]
    pub unsafe fn convert_float64_to_number(
        this: *mut Self,
        input: V<Float64>,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<Number>
    where
        Self: ConvertUntaggedToJsPrimitive<(), (), (), (), (), ()>,
    {
        V::cast::<JSPrimitive>(
            <Self as ConvertUntaggedToJsPrimitive<(), (), (), (), (), ()>>::convert_untagged_to_js_primitive(
                this,
                V::<Untagged>::from_v::<Float64>(input),
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                RegisterRepresentation::float64(),
                ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                minus_zero_mode,
            ),
        )
    }

    #[inline]
    pub unsafe fn bitcast_word32_to_float32(this: *mut Self, input: ConstOrV<Word32, u32>) -> V<Float32>
    where
        Self:
            ReduceIfReachableChange<Word32, WordRepresentation, FloatRepresentation, V<Word32>> + Resolve<Word32, u32>,
    {
        V::from_op_index(<Self as ReduceIfReachableChange<
            Word32,
            WordRepresentation,
            FloatRepresentation,
            V<Word32>,
        >>::reduce_if_reachable_change(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            ChangeOpKind::Bitcast,
            ChangeOpAssumption::NoAssumption,
            V::<Word32>::REP,
            V::<Float32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn change_int32_to_float32<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Float32>
    where
        T: GeneratingUnreachableOperations,
        Self: Resolve<Word32, u32>,
        W: ReduceOperationWith5Args<
                index::V<Word32>,
                WordRepresentation,
                FloatRepresentation,
                ReduceChangeContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
    {
        index::V::from_op_index(Self::reduce_if_reachable_change_3::<
            Word32,
            WordRepresentation,
            FloatRepresentation,
            V,
            W,
            X,
            Y,
            Z,
            T2,
        >(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const input),
            ChangeOpKind::SignedToFloat,
            ChangeOpAssumption::NoAssumption,
            index::V::<Word32>::REP,
            index::V::<Float32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int32_overflow_undefined_2(
        this: *mut Self,
        input: ConstOrV<Float64, f64>,
    ) -> V<Word32>
    where
        Self: ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, V<Float64>>
            + Resolve<Float64, f64>,
    {
        V::from_op_index(<Self as ReduceIfReachableChange<
            Float64,
            FloatRepresentation,
            WordRepresentation,
            V<Float64>,
        >>::reduce_if_reachable_change(
            this,
            <Self as Resolve<Float64, f64>>::resolve(this, &raw const input),
            ChangeOpKind::SignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoOverflow,
            V::<Float64>::REP,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn tag_smi<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: ConstOrV<Word32, u32>,
    ) -> index::V<Smi>
    where
        Self: Word32ShiftLeft + Resolve<Word32, u32> + BitcastWord32ToSmi<V, W, X, Y, Z, T2>,
    {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        // Do shift on 32bit values if Smis are stored in the lower word.
        let shifted = <Self as Word32ShiftLeft>::word32_shift_left(
            this,
            ConstOrV::<Word32, u32>::from_v(<Self as Resolve<Word32, u32>>::resolve(this, &raw const input)),
            ConstOrV::<Word32, u32>::new(smi_shift_bits as u32),
        );
        <Self as BitcastWord32ToSmi<V, W, X, Y, Z, T2>>::bitcast_word32_to_smi(this, shifted)
    }

    #[inline]
    pub unsafe fn untag_smi_smi_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Smi>,
    ) -> index::V<Word32>
    where
        Self:
            ReduceIfReachableShift<Word32, index::V<Word32>> + Resolve<Word32, u32> + TaggedBitcast<V, W, X, Y, Z, T2>,
    {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        Self::word32_shift_right_arithmetic_shift_out_zeros(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::bitcast_smi_to_word32_3::<V, W, X, Y, Z, T2>(this, input)),
            ConstOrV::<Word32, u32>::new(smi_shift_bits as u32),
        )
    }

    #[inline]
    pub unsafe fn untag_smi<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        input: index::V<Smi>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith4Args<index::V<Any>, ReduceTaggedBitcastContinuation<W>, X, Y, Z, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
            + Resolve<Word64, usize>
            + SmiConstant,
    {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        Self::word32_shift_right_arithmetic_shift_out_zeros_2::<V, W, X, Y, Z, T2>(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::bitcast_smi_to_word32_2::<V, W, X, Y, Z, T2>(this, input)),
            ConstOrV::<Word32, u32>::new(smi_shift_bits as u32),
        )
    }

    #[inline]
    pub unsafe fn untag_smi_smi(this: *mut Self, input: V<Smi>) -> V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T>
            + WrapInTupleIfNeeded_2<ConstantOp>
            + WrapInTupleIfNeeded_2<TaggedBitcastOp>
            + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        Self::word32_shift_right_arithmetic_shift_out_zeros_3(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::bitcast_smi_to_word32_5(this, input)),
            ConstOrV::<Word32, u32>::new(smi_shift_bits as u32),
        )
    }

    /// Load a trusted (indirect) pointer. Returns Smi or ExposedTrustedObject.
    #[inline]
    pub unsafe fn load_trusted_pointer<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        this: *mut Self,
        base: index::V<HeapObject>,
        kind: LoadOpKind,
        tag_range: CppHeapPointerTagRange,
        offset: i32,
    ) -> index::V<Object>
    where
        Self: ExternalConstant<V, T2_3, T2_2, Y> + Load,
        T: GeneratingUnreachableOperations,
        X: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                index::V<HeapObject>,
                index::V<Word64>,
                ReduceLoadTrustedPointerContinuation<W>,
                Y,
                Z,
                T2,
                T2_2,
                (),
                (),
            >,
    {
        let table_address = index::V::<Word64>::from_op_index(Self::isolate_field::<V, T2_3, T2_2, Y>(
            this,
            IsolateFieldId::TrustedPointerTable,
        ));
        let table = index::V::<Word64>::from_op_index(Self::load(
            this,
            table_address.base,
            LoadOpKind::raw_aligned().immutable(),
            MemoryRepresentation::uint_ptr(),
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
        ));
        Self::load_trusted_pointer_word64::<W, X, Y, Z, T2, T2_2>(this, base, table, kind, tag_range, offset)
    }

    #[inline]
    pub unsafe fn store_optional_op_index_atomic_memory_order<
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) where
        T: GeneratingUnreachableOperations,
        Self: IntPtrConstant + Word32Constant + Shift<W>,
        EmitProjectionReducer<X>: ReduceOperationWith11Args<ReduceStoreContinuation<X>, Y, Z, T2, T2_2, (), ()>,
    {
        Self::reduce_if_reachable_store_2::<V, W, X, Y, Z, T2, T2_2>(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_optional_op_index_atomic_memory_order_write_barrier_kind_3(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) where
        T: GeneratingUnreachableOperations,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceStore<V<None_>, (), (), ()>,
    {
        Self::reduce_if_reachable_store_4(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_optional_op_index<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) where
        T: GeneratingUnreachableOperations,
        Self: IntPtrConstant + Word32Constant + Shift<W>,
        EmitProjectionReducer<X>: ReduceOperationWith11Args<ReduceStoreContinuation<X>, Y, Z, T2, T2_2, (), ()>,
    {
        Self::store_optional_op_index_atomic_memory_order::<V, W, X, Y, Z, T2, T2_2>(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT),
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_i32<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        base: OpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        offset: i32,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) where
        T: GeneratingUnreachableOperations,
        Self: IntPtrConstant + Word32Constant + Shift<W>,
        EmitProjectionReducer<X>: ReduceOperationWith11Args<ReduceStoreContinuation<X>, Y, Z, T2, T2_2, (), ()>,
    {
        Self::store_optional_op_index::<V, W, X, Y, Z, T2, T2_2>(
            this,
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            value,
            kind,
            stored_rep,
            write_barrier,
            offset,
            0,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn store_atomic_memory_order<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        base: OpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) where
        T: GeneratingUnreachableOperations,
        Self: IntPtrConstant + Word32Constant + Shift<()>,
        EmitProjectionReducer<V>: ReduceOperationWith11Args<ReduceStoreContinuation<V>, W, X, Y, X, (), ()>,
    {
        Self::store_optional_op_index_atomic_memory_order::<EmitProjectionReducer<V>, (), V, W, X, Y, X>(
            this,
            base,
            OptionalOpIndex::from_op_index(OpIndex::invalid()),
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            0,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        );
    }

    #[inline]
    pub unsafe fn load_field<Rep: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        object: index::V<Object>,
        access: *const FieldAccess,
    ) -> index::V<Rep>
    where
        Self: LoadExternalPointer<V, W, X, Y, Z, T2> + ShiftRightLogical + Load,
    {
        Self::load_field_impl::<Rep, V, W, X, Y, Z, T2>(this, object.base, access)
    }

    #[inline]
    pub unsafe fn load_field_object<Obj: Copy, Class: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        object: index::V<Obj>,
        field: *const FieldAccessTS<Class, Float64>,
    ) -> index::V<Float64>
    where
        Self: LoadExternalPointer<V, W, X, Y, Z, T2> + ShiftRightLogical + Load,
    {
        Self::load_field_impl::<Float64, V, W, X, Y, Z, T2>(this, object.base, field as *const FieldAccess)
    }

    #[inline]
    pub unsafe fn load_field_impl<Rep: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        object: OpIndex,
        access: *const FieldAccess,
    ) -> index::V<Rep>
    where
        Self: LoadExternalPointer<V, W, X, Y, Z, T2> + ShiftRightLogical + Load,
    {
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let mut rep = MemoryRepresentation::from_machine_type(machine_type);
        let is_external_pointer_handle =
            turbofan_types::Type::is(&raw const (*access).type_, turbofan_types::Type::external_pointer());
        if is_external_pointer_handle {
            // Fields in the external pointer table contain a 32-bit handle, not a
            // 64-bit raw pointer.
            rep = MemoryRepresentation::uint32();
        }
        let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
        if (*access).is_immutable {
            kind = kind.immutable();
        }
        if *SharedFlag::to_bool(&raw const (*access).shared_base) {
            kind = kind.shared_base();
        }
        let mut value = index::V::<Rep>::from_op_index(Self::load(this, object, kind, rep, (*access).offset));
        if is_external_pointer_handle {
            value = index::V::<Rep>::cast_if_needed::<Word64>(
                <Self as LoadExternalPointer<V, W, X, Y, Z, T2>>::load_external_pointer(
                    this,
                    index::V::<Word32>::cast_if_needed::<Rep>(value),
                    (*access).external_pointer_tag,
                ),
            );
        }
        if (*access).is_bounded_size_access {
            value = index::V::<Rep>::cast_if_needed::<Word>(<Self as ShiftRightLogical>::shift_right_logical(
                this,
                index::V::<Word>::from_v::<Word64>(index::V::<Word64>::cast_if_needed::<Rep>(value)),
                ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                WordRepresentation::word_ptr(),
            ));
        }
        value
    }

    /// Helpers to read the most common fields.
    /// TODO(nicohartmann@): Strengthen this to `V<HeapObject>`.
    #[inline]
    pub unsafe fn load_map_field(this: *mut Self, object: V<Object>, shared_base: SharedFlag) -> V<Map>
    where
        Self: LoadExternalPointer<(), (), (), (), (), ()> + ShiftRightLogical + Load,
    {
        Self::load_field::<Map, (), (), (), (), (), ()>(
            this,
            object,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, shared_base),
        )
    }

    #[inline]
    pub unsafe fn load_instance_type_field(this: *mut Self, map: V<Map>) -> V<Word32>
    where
        Self: LoadExternalPointer<(), (), (), (), (), ()> + ShiftRightLogical + Load,
    {
        Self::load_field::<Word32, (), (), (), (), (), ()>(
            this,
            V::<Object>::from_v::<Map>(map),
            &AccessBuilder::for_map_instance_type(),
        )
    }

    #[inline]
    pub unsafe fn load_heap_number_value(this: *mut Self, heap_number: V<HeapNumber>) -> V<Float64>
    where
        Self: LoadExternalPointer<(), (), (), (), (), ()> + ShiftRightLogical + Load,
    {
        Self::load_field_object::<HeapNumber, HeapNumber, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_number,
            &AccessBuilderTS::for_heap_number_value(),
        )
    }

    #[inline]
    pub unsafe fn store_field<Base: Copy>(this: *mut Self, object: V<Base>, access: *const FieldAccess, value: V<Any>)
    where
        Self: StoreFieldImpl<Base>,
    {
        <Self as StoreFieldImpl<Base>>::store_field_impl(
            this,
            object,
            access,
            value,
            (*access).maybe_initializing_or_transitioning_store,
        );
    }

    #[inline]
    pub unsafe fn initialize_field<Object: Copy, Class: Copy>(
        this: *mut Self,
        object: *mut Uninitialized<Object>,
        access: *const FieldAccessTS<Class, Word32>,
        value: ConstOrV<Word32, u32>,
    ) where
        Self: StoreFieldImpl<Object> + Resolve<Word32, u32>,
    {
        <Self as StoreFieldImpl<Object>>::store_field_impl(
            this,
            Uninitialized::<Object>::object(object),
            access as *const FieldAccess,
            V::<Any>::from_v::<Word32>(<Self as Resolve<Word32, u32>>::resolve(this, &raw const value)),
            true,
        );
    }

    #[inline]
    pub unsafe fn initialize_field_object<Object: Copy>(
        this: *mut Self,
        object: *mut Uninitialized<Object>,
        access: *const FieldAccessTS<objects::Object, Map>,
        value: V<Map>,
    ) where
        Self: StoreFieldImpl<Object>,
    {
        <Self as StoreFieldImpl<Object>>::store_field_impl(
            this,
            Uninitialized::<Object>::object(object),
            access as *const FieldAccess,
            V::<Any>::from_v::<Map>(Self::resolve::<Map>(this, value)),
            true,
        );
    }

    /// TODO(nicohartmann): Remove `initialize_field` once fully transitioned to
    /// `FieldAccess`.
    #[inline]
    pub unsafe fn initialize_field_field_access<T_2: Copy>(
        this: *mut Self,
        object: *mut Uninitialized<T_2>,
        access: *const FieldAccess,
        value: V<Any>,
    ) where
        Self: StoreFieldImpl<T_2>,
    {
        <Self as StoreFieldImpl<T_2>>::store_field_impl(
            this,
            Uninitialized::<T_2>::object(object),
            access,
            value,
            true,
        );
    }

    #[inline]
    pub unsafe fn store_field_impl_2<Base: Copy>(
        this: *mut Self,
        object: V<Base>,
        access: *const FieldAccess,
        mut value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) where
        Self: ReduceIfReachableShift<Word, V<Word>> + Resolve<Word32, u32> + Store,
    {
        // External pointer must never be stored by optimized code.
        // SandboxedPointers are not currently stored by optimized code.
        if (*access).is_bounded_size_access {
            value = V::<Any>::from_v::<Word>(Self::shift_left_2(
                this,
                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(value)),
                ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                WordRepresentation::word_ptr(),
            ));
        }
        let kind = LoadOpKind::aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::from_machine_type(machine_type);
        <Self as Store>::store(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn store_field_impl<Base: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        object: index::V<Base>,
        access: *const FieldAccess,
        mut value: index::V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) where
        T: GeneratingUnreachableOperations,
        Self: Resolve<Word32, u32>
            + Word32Constant
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + IntPtrConstant
            + Shift<()>,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>
            + ReduceOperationWith11Args<ReduceStoreContinuation<W>, X, Y, Z, T2, (), ()>,
    {
        // External pointer must never be stored by optimized code.
        // SandboxedPointers are not currently stored by optimized code.
        if (*access).is_bounded_size_access {
            value = index::V::<Any>::from_v::<Word>(Self::shift_left::<V, W, X, Y, Z, T2>(
                this,
                index::V::<Word>::from_v::<Word64>(index::V::<Word64>::cast::<Any>(value)),
                ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                WordRepresentation::word_ptr(),
            ));
        }
        let kind = LoadOpKind::aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::from_machine_type(machine_type);
        Self::store_i32::<V, (), W, X, Y, Z, T2>(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn store_field_impl_3<Base: Copy>(
        this: *mut Self,
        object: V<Base>,
        access: *const FieldAccess,
        mut value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T>
            + WrapInTupleIfNeeded_2<ConstantOp>
            + WrapInTupleIfNeeded_2<MakeTupleOp>
            + WrapInTupleIfNeeded_2<StoreOp>,
    {
        // External pointer must never be stored by optimized code.
        // SandboxedPointers are not currently stored by optimized code.
        if (*access).is_bounded_size_access {
            value = V::<Any>::from_v::<Word>(Self::shift_left_4(
                this,
                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(value)),
                ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                WordRepresentation::word_ptr(),
            ));
        }
        let kind = LoadOpKind::aligned((*access).base_is_tagged);
        let mut machine_type = (*access).machine_type;
        if machine_type.IsMapWord() {
            machine_type = MachineType::TaggedPointer();
        }
        let rep = MemoryRepresentation::from_machine_type(machine_type);
        Self::store_i32_2(
            this,
            object.base,
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).offset,
            maybe_initializing_or_transitioning,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn array_buffer_not_valid(
        this: *mut Self,
        object: V<JSArrayBufferView>,
        mode: TypedArrayAccessMode,
    ) -> V<Word32>
    where
        Self: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + Load
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Resolve<Word32, u32>,
    {
        let buffer = Self::load_field::<HeapObject, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSArrayBufferView>(object),
            &AccessBuilder::for_js_array_buffer_view_buffer(),
        );
        let bitfield = Self::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(buffer),
            &AccessBuilder::for_js_array_buffer_bit_field(),
        );
        Self::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(bitfield),
            ConstOrV::<Word32, u32>::new(JSArrayBuffer::not_valid_mask(mode)),
        )
    }

    #[inline]
    pub unsafe fn allocate<T_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        size: ConstOrV<Word64, usize>,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized<T_2>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsWord64<index::V<Word64>, ReduceAllocateContinuation<V>, X, Y, Z, T2, (), ()>,
        Self: Resolve<Word64, usize>,
    {
        (*this).in_object_initialization = true;
        Uninitialized::new(index::V::<T_2>::from_op_index(Self::reduce_if_reachable_allocate_2::<V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word64, usize>>::resolve(this, &raw const size),
            type_,
            alignment,
        )))
    }

    #[inline]
    pub unsafe fn allocate_heap_number_with_value(
        this: *mut Self,
        value: V<Float64>,
        factory: *mut Factory,
    ) -> V<HeapNumber>
    where
        Self: Allocate<HeapNumber, (), ()>
            + WordConstant<(), (), (), ()>
            + StoreFieldImpl<HeapNumber>
            + HeapConstant<Map>,
    {
        let mut result = <Self as Allocate<HeapNumber, (), ()>>::allocate(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                size_of::<HeapNumber>() as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        Self::initialize_field_field_access::<HeapNumber>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut result,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(<Self as HeapConstant<Map>>::heap_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<Factory>::heap_number_map(factory as *mut FactoryBase<Factory>),
            )),
        );
        Self::initialize_field_field_access::<HeapNumber>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut result,
            &AccessBuilder::for_heap_number_value(),
            V::<Any>::from_v::<Float64>(value),
        );
        Self::finish_initialization::<HeapNumber>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut result,
        )
    }

    #[inline]
    pub unsafe fn select<T_2: Copy, U_2: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: index::V<T_2>,
        vfalse: index::V<U_2>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> index::V<U_2>
    where
        T: GeneratingUnreachableOperations,
        V: ReduceSelect<W, X, Y, Z, T2>,
        Self: Resolve<Word32, u32>,
    {
        index::V::from_op_index(Self::reduce_if_reachable_select::<T_2, U_2, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const cond),
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn word32_select<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: ConstOrV<Word32, u32>,
        vfalse: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        V: ReduceSelect<W, X, Y, Z, T2>,
        Self: Resolve<Word32, u32>,
    {
        Self::select::<Word32, Word32, V, W, X, Y, Z, T2>(
            this,
            ConstOrV::<Word32, u32>::from_v(<Self as Resolve<Word32, u32>>::resolve(this, &raw const cond)),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const vtrue),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const vfalse),
            RegisterRepresentation::word32(),
            BranchHint::None,
            SelectOpImplementation::Any,
        )
    }

    #[inline]
    pub unsafe fn conditional<V: Copy>(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: index::V<Float64>,
        vfalse: index::V<Float64>,
        hint: BranchHint,
    ) -> index::V<Float64>
    where
        T: GeneratingUnreachableOperations,
        SelectLoweringReducer<V>: ReduceSelect<(), (), (), (), ()>,
        Self: Resolve<Word32, u32>,
    {
        Self::select::<Float64, Float64, SelectLoweringReducer<V>, (), (), (), (), ()>(
            this,
            ConstOrV::<Word32, u32>::from_v(<Self as Resolve<Word32, u32>>::resolve(this, &raw const cond)),
            vtrue,
            vfalse,
            index::V::<Float64>::REP.base,
            hint,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn call_runtime_impl_no_arguments<V: Copy, const N: i32, W: Copy, Desc: Copy, X: Copy>(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: index::V<Context>,
        args: *const NoArguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> index::V<V>
    where
        T: GeneratingUnreachableOperations + Data + OutputGraph,
        Self: ExternalConstant<W, X, (), ()> + Word32Constant + Call<AnyOrNone> + HeapConstant<Code>,
        RuntimeDescriptor<Desc>: Create_2,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::invalid();
        }
        let result_size = (*Runtime::function_for_id(FunctionId::from_raw(N))).result_size as i32;
        let compiling_builtins = matches!(
            PipelineData::pipeline_kind(<T as Data>::data(Self::asm(this))),
            TurboshaftPipelineKind::TSABuiltin
        );
        let mut arguments = rt::room!(SmallVector<OpIndex, 8>);
        CallDescriptorBuilder::arguments_to_vector_no_arguments(&raw mut arguments, *args);
        let _arguments = rt::guard(&raw mut arguments);
        let actual_argument_count = <SmallVector<OpIndex, 8>>::size(&raw const arguments);
        <SmallVector<OpIndex, 8>>::push_back(
            &raw mut arguments,
            <Self as ExternalConstant<W, X, (), ()>>::external_constant(
                this,
                ExternalReference::create_function_id(FunctionId::from_raw(N)),
            ),
        );
        <SmallVector<OpIndex, 8>>::push_back(
            &raw mut arguments,
            <Self as Word32Constant>::word32_constant(this, actual_argument_count as i32).base,
        );
        <SmallVector<OpIndex, 8>>::push_back(&raw mut arguments, context.base);
        let isolate = PipelineData::isolate(<T as Data>::data(Self::asm(this)));
        let desc = <RuntimeDescriptor<Desc> as Create_2>::create(
            actual_argument_count,
            Graph::graph_zone(<T as OutputGraph>::output_graph(Self::asm(this))),
            lazy_deopt_on_throw,
            !compiling_builtins,
        );
        index::V::cast_if_needed::<AnyOrNone>(<Self as Call<AnyOrNone>>::call(
            this,
            index::V::<CallTarget>::from_v::<Code>(Self::c_entry_stub_constant(
                this,
                isolate,
                result_size,
                ArgvMode::Stack,
                false,
            )),
            frame_state,
            vector_of::<SmallVector<OpIndex, 8>, OpIndex>(&raw mut arguments).to_op_index_vector(),
            desc,
            DESCRIPTOR_EFFECTS,
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_lazy_frame_state_no_arguments<V: Copy, const N: i32, W: Copy, Desc: Copy, X: Copy>(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: index::V<Context>,
        args: *const NoArguments,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> index::V<V>
    where
        T: GeneratingUnreachableOperations + Data + OutputGraph,
        Self: ExternalConstant<W, X, (), ()> + Word32Constant + Call<AnyOrNone> + HeapConstant<Code>,
        RuntimeDescriptor<Desc>: Create_2,
    {
        Self::call_runtime_impl_no_arguments::<V, N, W, Desc, X>(this, frame_state, context, args, lazy_deopt_on_throw)
    }

    #[inline]
    pub unsafe fn call_runtime_no_arguments<V: Copy, const N: i32, W: Copy, Desc: Copy, X: Copy>(
        this: *mut Self,
        context: index::V<Context>,
        args: *const NoArguments,
    ) -> index::V<V>
    where
        T: GeneratingUnreachableOperations + Data + OutputGraph,
        Self: ExternalConstant<W, X, (), ()> + Word32Constant + Call<AnyOrNone> + HeapConstant<Code>,
        RuntimeDescriptor<Desc>: Create_2,
    {
        Self::call_runtime_impl_no_arguments::<V, N, W, Desc, X>(
            this,
            OptionalV::<LazyFrameState>::nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }

    /// TODO(14108): Annotate runtime functions as not having side effects
    /// where appropriate.
    #[inline]
    pub unsafe fn wasm_call_runtime<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        zone: *mut Zone,
        f: FunctionId,
        args: initializer_list<OpIndex>,
        mut context: index::V<Context>,
        can_throw: CanThrow,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + GraphZone,
        EmitProjectionReducer<V>: ReduceOperation<ReduceLoadRootRegisterContinuation<V>, W, X, Y, Z, (), ()>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<V>, Z, W>,
        Self: Word32Constant + Call<AnyOrNone> + Load,
    {
        let fun = Runtime::function_for_id(f);
        let isolate_root =
            Self::load_root_register::<V, EmitProjectionReducer<V>, W, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(
                Self::asm(this),
            ));
        let builtin_slot_offset = IsolateData::builtin_slot_offset(builtin::WasmCEntry);
        let centry_stub = Self::load(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            isolate_root,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            builtin_slot_offset,
        );
        // CallRuntime is always called with 0 or 1 argument, so a vector of size 4
        // always suffices.
        rt::local!(SmallZoneVector<OpIndex, 4>, centry_args = SmallZoneVector::<OpIndex, 4>::construct::<{ INLINE_SIZE_4 }>(zone));
        for mut arg in rt::values(args.begin(), args.end()) {
            SmallVectorZoneAllocator::<OpIndex, 4>::emplace_back(
                centry_args as *mut SmallVectorZoneAllocator<OpIndex, 4>,
                &raw mut arg,
            );
        }
        SmallVectorZoneAllocator::<OpIndex, 4>::emplace_back(
            centry_args as *mut SmallVectorZoneAllocator<OpIndex, 4>,
            &mut Self::external_constant::<V, EmitProjectionReducer<V>, Z, W>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::create_function_id(f),
            ),
        );
        SmallVectorZoneAllocator::<OpIndex, 4>::emplace_back_2::<Word32>(
            centry_args as *mut SmallVectorZoneAllocator<OpIndex, 4>,
            &mut <Self as Word32Constant>::word32_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*fun).nargs as i32,
            ),
        );
        SmallVectorZoneAllocator::<OpIndex, 4>::emplace_back_2::<Context>(
            centry_args as *mut SmallVectorZoneAllocator<OpIndex, 4>,
            &raw mut context,
        );
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            <T as GraphZone>::graph_zone(Self::asm(this)),
            f,
            (*fun).nargs as i32,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        ) as *const CallDescriptor;
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            <T as GraphZone>::graph_zone(Self::asm(this)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        <Self as Call<AnyOrNone>>::call(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<CallTarget>::from_op_index(centry_stub),
            OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
            vector_of_small_zone_vector::<OpIndex, 4>(centry_args).to_op_index_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn frame_state_2<
        FrameStateType: Copy,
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
        inputs: ConstVector<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> index::V<FrameStateType>
    where
        T: GeneratingUnreachableOperations,
        X: ReduceOperationWith3ArgsOpIndexVectorVector<
                ConstVector<OpIndex>,
                ReduceFrameStateContinuation<W>,
                Y,
                Z,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
            >,
    {
        index::V::<FrameStateType>::cast_op_index(Self::reduce_if_reachable_frame_state_3::<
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
        >(this, inputs, inlined, data))
    }

    #[inline]
    pub unsafe fn trap_if_not(this: *mut Self, condition: ConstOrV<Word32, u32>, trap_id: TrapId)
    where
        Self: ReduceIfReachableTrapIf + Resolve<Word32, u32>,
    {
        <Self as ReduceIfReachableTrapIf>::reduce_if_reachable_trap_if(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const condition),
            OptionalV::<EagerFrameState>::new(),
            true,
            trap_id,
        );
    }

    #[inline]
    pub unsafe fn phi_bigint<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<BigInt>>) -> index::V<BigInt>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<BigInt>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_boolean<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<Boolean>>) -> index::V<Boolean>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Boolean>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_object<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<Object>>) -> index::V<Object>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Object>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_string<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<String>>) -> index::V<String>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<String>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_heap_number<V: Copy>(
        this: *mut Self,
        inputs: *const Vector<index::V<Union<HeapNumber, Undefined>>>,
    ) -> index::V<Union<HeapNumber, Undefined>>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Union<HeapNumber, Undefined>>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_number<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<Number>>) -> index::V<Number>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Number>::REP,
        ))
    }

    #[inline]
    pub unsafe fn phi_float64<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<Float64>>) -> index::V<Float64>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Float64>::REP.base,
        ))
    }

    #[inline]
    pub unsafe fn phi<V: Copy>(this: *mut Self, inputs: *const Vector<index::V<Word32>>) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return index::V::from_op_index(OpIndex::invalid());
        }
        // Downcast from typed `V<T>` wrapper to `OpIndex`.
        let inputs_begin = (*inputs).data() as *mut OpIndex;
        index::V::from_op_index(<Self as PhiOpIndex<V, (), ()>>::phi(
            this,
            vector_of_with_size::<*mut OpIndex, Vector<OpIndex>>(inputs_begin, (*inputs).length() as usize)
                .to_op_index_vector(),
            index::V::<Word32>::REP.base,
        ))
    }

    #[inline]
    pub unsafe fn catch_block_begin_3(this: *mut Self) -> V<Object>
    where
        T: GeneratingUnreachableOperations
            + CurrentBlock
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock,
        Self: PhiOpIndex<(), (), ()>,
    {
        V::<Object>::from_op_index(Self::reduce_if_reachable_catch_block_begin_3::<()>(this))
    }

    #[inline]
    pub unsafe fn goto<V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self, destination: *mut Block)
    where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        UniformReducerAdapter<W>: ReduceGoto_2<X, Y>,
    {
        let is_backedge = Block::is_bound(destination);
        Self::goto_with_is_backedge::<V, W, X, Y>(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(this: *mut Self, destination: *mut Block)
    where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        let is_backedge = Block::is_bound(destination);
        Self::goto_with_is_backedge_4::<V, W, X, Y, Z>(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_with_is_backedge<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        UniformReducerAdapter<W>: ReduceGoto_2<X, Y>,
    {
        Self::reduce_if_reachable_goto_2::<V, W, X, Y>(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn goto_with_is_backedge_4<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        destination: *mut Block,
        is_backedge: bool,
    ) where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        Self::reduce_if_reachable_goto_block_2::<V, W, X, Y, Z>(this, destination, is_backedge);
    }

    #[inline]
    pub unsafe fn comment<V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self, message: *const i8)
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWithArgsStr<ReduceCommentContinuation<V>, X, Y, Y, (), ()>,
    {
        Self::reduce_if_reachable_comment_2::<V, W, X, Y>(this, message);
    }

    #[inline]
    pub unsafe fn comment_string(this: *mut Self, message: *const string)
    where
        T: Data,
        Self: CommentStr,
    {
        let length = string::length(message).wrapping_add(1);
        let zone_buffer = Zone::allocate_array_2::<i8>(
            ZoneWithName::arrow(PipelineData::compilation_zone(<T as Data>::data(Self::asm(this)))),
            length,
        );
        mem_copy(zone_buffer as *mut rt::c_void, string::c_str(message) as *const rt::c_void, length);
        <Self as CommentStr>::comment(this, zone_buffer);
    }

    #[inline]
    pub unsafe fn code_comment(this: *mut Self, message: MessageWithSourceLocation)
    where
        Self: Comment,
    {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(Use::new::<ostream>(print_str(s as *mut ostream, message.message)));
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            <Self as Comment>::comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn store_data_view_element<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        object: index::V<Object>,
        storage: index::V<Word64>,
        index: index::V<Word64>,
        value: OpIndex,
        is_little_endian: ConstOrV<Word32, u32>,
        element_type: ExternalArrayType,
    ) where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith6ArgsObjectWord64<
                index::V<Object>,
                index::V<Word64>,
                index::V<Word32>,
                ReduceStoreDataViewElementContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        Self::reduce_if_reachable_store_data_view_element::<V, W, X, Y, Z, T2>(
            this,
            object,
            storage,
            index,
            value,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const is_little_endian),
            element_type,
        );
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map_constant(this: *mut Self) -> V<Map>
    where
        T: Data,
        Self: HeapConstant<Map> + LoadRootRegister + Load,
    {
        Self::load_root::<Map, { RootIndex::SeqTwoByteStringMap as u16 }>(this)
    }

    #[inline]
    pub unsafe fn undefined_constant(this: *mut Self) -> V<Undefined>
    where
        T: Data,
        Self: HeapConstant<Undefined> + LoadRootRegister + Load,
    {
        Self::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(this)
    }

    #[inline]
    pub unsafe fn resolve_word32(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T> + WrapInTupleIfNeeded<ConstantOp>,
    {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                GraphEmitter<StackBottom<T, U>>,
                T,
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }

    #[inline]
    pub unsafe fn resolve_word32_3(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<ConstantOp>,
    {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                (),
                (),
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }

    /// These methods are used by the assembler macros (BIND, BIND_LOOP, GOTO,
    /// GOTO_IF).
    #[inline]
    pub unsafe fn control_flow_helper_bind<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        label: *mut Label<V>,
        bind_location: SourceLocation,
    ) -> W
    where
        V: BindWithAssembler<T, W, X, Y, Z>,
    {
        // LoopLabels need to be bound with `BIND_LOOP` instead of `BIND`.
        <V as BindWithAssembler<T, W, X, Y, Z>>::bind(label as *mut V, Self::asm(this), bind_location)
    }

    #[inline]
    pub unsafe fn control_flow_helper_while(
        ret: *mut TupleBoolLoopLabel,
        this: *mut Self,
        cond_builder: *mut function_2<V<Word32>>,
    ) where
        T: NewBlock + NewLoopHeader + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Goto + BranchAndBind,
    {
        rt::object!(
            LoopLabel_2,
            loop_header = LoopLabel_2::construct::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>, T>(
                this,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            loop_exit = Label::<LabelBase_2<false>>::construct::<
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                T,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        Self::control_flow_helper_goto_loop_label_ref::<
            LabelBase_2<true>,
            LabelBaseBlockData_2<true>,
            optional<tuple_0>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(this, loop_header, rt::zeroed!(tuple_0));
        let bound =
            LoopLabel_2::bind_loop::<T>(loop_header, Self::asm(this), SourceLocation::current_if_debug()).parts().0;
        let cond = function_2::<V<Word32>>::call(cond_builder);
        Self::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(
            this,
            ConditionWithHint::new(cond, BranchHint::None),
            loop_exit,
            rt::zeroed!(tuple_0),
        );
        make_tuple_label(ret, bound, loop_header, loop_exit);
    }

    #[inline]
    pub unsafe fn control_flow_helper_end_while_loop(
        this: *mut Self,
        header_label: *mut LoopLabel_2,
        exit_label: *mut Label<LabelBase_2<false>>,
    ) where
        T: GeneratingUnreachableOperations + CurrentBlock + Bind + FinalizeLoop,
        Self: Goto,
    {
        Self::control_flow_helper_goto_loop_label_ref::<
            LabelBase_2<true>,
            LabelBaseBlockData_2<true>,
            optional<tuple_0>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(this, header_label, rt::zeroed!(tuple_0));
        Self::control_flow_helper_end_loop::<LabelBase_2<true>, LabelBaseBlockData_2<true>, optional<tuple_0>>(
            this,
            header_label,
        );
        Self::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(
            this,
            exit_label,
            SourceLocation::current_if_debug(),
        );
    }

    #[inline]
    pub unsafe fn control_flow_helper_goto<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        label: *mut Label<V>,
        values: W,
    ) where
        *mut T: ResolveAll<W, X, Y, T2>,
        V: GotoWithAssembler<T, X, U>,
    {
        let resolved_values = <*mut T as ResolveAll<W, X, Y, T2>>::resolve_all(Self::asm(this), values);
        <V as GotoWithAssembler<T, X, U>>::goto(label as *mut V, Self::asm(this), &raw const resolved_values);
    }

    #[inline]
    pub unsafe fn control_flow_helper_goto_loop_label_ref<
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
        label: *mut LoopLabel<V, W, X>,
        values: Y,
    ) where
        *mut T: ResolveAll<Y, Z, T2, T2_3>,
        LoopLabel<V, W, X>: GotoWithAssemblerTuple<T, Z, U>,
    {
        let resolved_values = <*mut T as ResolveAll<Y, Z, T2, T2_3>>::resolve_all(Self::asm(this), values);
        <LoopLabel<V, W, X> as GotoWithAssemblerTuple<T, Z, U>>::goto(
            label,
            Self::asm(this),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn control_flow_helper_goto_if<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label<V>,
        values: W,
    ) where
        *mut T: ResolveAll<W, X, Y, T2>,
        V: GotoIf<T, X, U>,
    {
        let resolved_values = <*mut T as ResolveAll<W, X, Y, T2>>::resolve_all(Self::asm(this), values);
        <V as GotoIf<T, X, U>>::goto_if(
            label as *mut V,
            Self::asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline]
    pub unsafe fn control_flow_helper_goto_if_not<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        condition: ConditionWithHint,
        label: *mut Label<V>,
        values: W,
    ) where
        *mut T: ResolveAll<W, X, Y, T2>,
        V: GotoIfNot<T, X, U>,
    {
        let resolved_values = <*mut T as ResolveAll<W, X, Y, T2>>::resolve_all(Self::asm(this), values);
        <V as GotoIfNot<T, X, U>>::goto_if_not(
            label as *mut V,
            Self::asm(this),
            condition.condition().base,
            condition.hint(),
            &raw const resolved_values,
        );
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_catch_block_begin_3<V: Copy>(this: *mut Self) -> OpIndex
    where
        T: GeneratingUnreachableOperations
            + CurrentBlock
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock,
        Self: PhiOpIndex<V, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_catch_block_begin_2::<V>(rt::base_after::<AssemblerData, _, _>(Self::asm(this))).base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_convert_untagged_to_js_primitive_assembler<V: Copy>(
        this: *mut Self,
        args: index::V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceConvertUntaggedToJsPrimitive,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <MachineLoweringReducer<V> as ReduceConvertUntaggedToJsPrimitive>::reduce_convert_untagged_to_js_primitive(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_is_assembler<V: Copy>(
        this: *mut Self,
        args: index::V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        MachineLoweringReducer<V>: ReduceFloatIs,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <MachineLoweringReducer<V> as ReduceFloatIs>::reduce_float_is(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto_2<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        UniformReducerAdapter<W>: ReduceGoto_2<X, Y>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        VariableReducer::<V>::reduce_goto::<W, T, X, Y>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_change_float_representation_float_representation<
        const N: usize,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        args: index::V<FloatWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        Self: Word32Constant,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>:
            Asm<T> + WrapInTupleIfNeeded<ConstantOp> + WrapInTupleIfNeeded<ChangeOp>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_change::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            W,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Untagged>::from_v::<FloatWithBits<N>>(args),
            args_2,
            args_3,
            args_4.base,
            args_5.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_change_float_representation_word_representation<
        const N: usize,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        args: index::V<FloatWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        Self: Word32Constant,
        EmitProjectionReducer<W>: ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith5Args<
                index::V<Untagged>,
                RegisterRepresentation,
                RegisterRepresentation,
                ReduceChangeContinuation<W>,
                Y,
                Z,
                T2,
                X,
                (),
                (),
            >,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_change::<W, T, U, X, Y, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Untagged>::from_v::<FloatWithBits<N>>(args),
            args_2,
            args_3,
            args_4.base,
            args_5.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_change_word_representation_float_representation<
        const N: usize,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        args: index::V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        Self: Word32Constant,
        EmitProjectionReducer<W>: ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith5Args<
                index::V<Untagged>,
                RegisterRepresentation,
                RegisterRepresentation,
                ReduceChangeContinuation<W>,
                Y,
                Z,
                T2,
                X,
                (),
                (),
            >,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_change::<W, T, U, X, Y, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Untagged>::from_v::<WordWithBits<N>>(args),
            args_2,
            args_3,
            args_4.base,
            args_5.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_change_2<const N: usize, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: index::V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        Self: Word32Constant,
        EmitProjectionReducer<W>: ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith5Args<
                index::V<Untagged>,
                RegisterRepresentation,
                RegisterRepresentation,
                ReduceChangeContinuation<W>,
                Y,
                Z,
                T2,
                X,
                (),
                (),
            >,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_change::<W, T, U, X, Y, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Untagged>::from_v::<WordWithBits<N>>(args),
            args_2,
            args_3,
            args_4.base,
            args_5.base,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_binop_v<const N: usize, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: index::V<FloatWithBits<N>>,
        args_2: index::V<FloatWithBits<N>>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock
            + Bind
            + NewBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>:
            Asm<T> + WrapInTupleIfNeeded<FloatBinopOp> + WrapInTupleIfNeeded<ConstantOp>,
        X: ReduceFloatUnary<(), ()>,
        Self: Goto + Branch + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_float_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            W,
            T,
            T,
            U,
            X,
            Y,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Float>::from_v::<FloatWithBits<N>>(args),
            index::V::<Float>::from_v::<FloatWithBits<N>>(args_2),
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_float_binop_float<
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
        args: index::V<Float>,
        args_2: index::V<Float>,
        args_3: FloatBinopOpKind,
        args_4: FloatRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + Bind + NewBlock + CurrentBlock,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsFloat<index::V<Float>, ReduceFloatBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float64, ReduceConstantContinuation<W>, X, Y>,
        Z: ReduceFloatUnary<T2_2, T2_3>,
        Self: Goto + Branch + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_float_binop::<W, X, Y, T, U, Z, T2, T2_2, T2_3>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_state_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith3ArgsOpIndexVectorVector<
                ConstVector<OpIndex>,
                ReduceFrameStateContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_frame_state::<ConstVector<OpIndex>, W, X, Y, Z, Z, T2, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_major_gc_for_compiler_testing<
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<V>, X, Y, Z, T2, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_major_gc_for_compiler_testing::<W, X, Y, Z, T2, (), Y, Z, ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_overflow_checked_binop_args_word<
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        this: *mut Self,
        args: index::V<Word>,
        args_2: index::V<Word>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWord<index::V<Word>, ReduceOverflowCheckedBinopContinuation<W>, X, Y>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWithArgs<ConstVector<index::V<Any>>, ReduceMakeTupleContinuation<W>, Y, Z, T2, X, (), ()>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_overflow_checked_binop::<W, X, Y, T, U, Z, T2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_overflow_checked_binop_args_v<const N: usize, V: Copy, W: Copy>(
        this: *mut Self,
        args: index::V<WordWithBits<N>>,
        args_2: index::V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        W: GetSourcePositionFor,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T>
            + WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<ConstantOp>
            + WrapInTupleIfNeeded<MakeTupleOp>,
        Self: Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_overflow_checked_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            W,
            T,
            T,
            U,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Word>::from_v::<WordWithBits<N>>(args),
            index::V::<Word>::from_v::<WordWithBits<N>>(args_2),
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_shift_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: index::V<Word>,
        args_2: index::V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_shift::<W, X, Y, Z, T2, T, U>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_shift_v_2<const N: usize, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: index::V<WordWithBits<N>>,
        args_2: index::V<Word32>,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
        Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_shift::<W, X, Y, Z, T2, T, U>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Word>::from_v::<WordWithBits<N>>(args),
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_store_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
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
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        Self: IntPtrConstant + Word32Constant + Shift<W>,
        EmitProjectionReducer<X>: ReduceOperationWith11Args<ReduceStoreContinuation<X>, Y, Z, T2, T2_2, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_store::<T, U, W, X, Y, Z, T2, T2_2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word_binop_word<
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
        args: index::V<Word>,
        args_2: index::V<Word>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + OutputGraph + duplication_optimization_reducer::Get,
        Self: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
            + Resolve<Word64, usize>
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + Word32Constant
            + WordConstant<T2_2, T2_4, T2_5, T2_6>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + ShiftRightArithmetic<T2_3>
            + ShiftRightLogical
            + RotateRight<T2_3>,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsWordWord32<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<W>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            > + ReduceOperation_2<ReduceUnreachableContinuation<W>, X, Y, T2, (), ()>
            + ReduceOperationWith4ArgsWordWordBinopOpKind<index::V<Word>, ReduceWordBinopContinuation<W>, T2, X>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, T2, X>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        MachineOptimizationReducer::<V>::reduce_word_binop::<W, T, U, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word_binop_2<
        const N: usize,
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
        args: index::V<WordWithBits<N>>,
        args_2: index::V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        V: ReduceWordBinop<W, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <V as ReduceWordBinop<W, T2, T2_2, T2_3, T2_4, T2_5, T2_6>>::reduce_word_binop(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Word>::from_v::<WordWithBits<N>>(args),
            index::V::<Word>::from_v::<WordWithBits<N>>(args_2),
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_op_index<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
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
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith7Args<ReduceLoadContinuation<V>, X, Y, Z, T2, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_load::<W, X, Y, Z, Z, T2, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tagged_bitcast_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<V>, X, Y, Z, T2, (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_tagged_bitcast::<OpIndex, W, X, Y, Z, Z, T2, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_frame_state_3<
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
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        X: ReduceOperationWith3ArgsOpIndexVectorVector<
                ConstVector<OpIndex>,
                ReduceFrameStateContinuation<W>,
                Y,
                Z,
                T2_2,
                T2_3,
                T2_4,
                T2_5,
            >,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_frame_state_2::<ConstVector<OpIndex>, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_store_4(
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
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceStore<V<None_>, (), (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <MachineOptimizationReducer<EmitProjectionReducer<Self>> as ReduceStore<V<None_>, (), (), ()>>::reduce_store(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word_binop_word_3(
        this: *mut Self,
        args: V<Word>,
        args_2: V<Word>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        MachineOptimizationReducer<EmitProjectionReducer<Self>>: ReduceWordBinop<(), (), (), (), (), (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <MachineOptimizationReducer<EmitProjectionReducer<Self>> as ReduceWordBinop<(), (), (), (), (), (), ()>>::reduce_word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3, args_4).base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word_binop_v_3<const N: usize, V: Copy>(
        this: *mut Self,
        args: index::V<WordWithBits<N>>,
        args_2: index::V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        V: ReduceWordBinop<(), (), (), (), (), (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        <V as ReduceWordBinop<(), (), (), (), (), (), ()>>::reduce_word_binop(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            index::V::<Word>::from_v::<WordWithBits<N>>(args),
            index::V::<Word>::from_v::<WordWithBits<N>>(args_2),
            args_3,
            args_4,
        )
        .base
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_tagged_bitcast_4<V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + duplication_optimization_reducer::Get
            + PhaseZone
            + CurrentBlock,
        ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
        EmitProjectionReducer<ValueNumberingReducer<Self>>: Asm<T> + WrapInTupleIfNeeded<TaggedBitcastOp>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<StackCheckLoweringReducer<V>>::reduce_tagged_bitcast_op_index::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            GraphEmitter<StackBottom<T, U>>,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3, args_4)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word64_add3_2<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        args: index::V<Word64>,
        args_2: index::V<Word64>,
        args_3: index::V<Word64>,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations,
        EmitProjectionReducer<V>:
            ReduceOperationWith3ArgsOpIndex<index::V<Word64>, ReduceWord64Add3Continuation<V>, W, X, Y, (), (), ()>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<V>::reduce_word64_add3::<
            index::V<Word64>,
            EmitProjectionReducer<V>,
            W,
            X,
            Y,
            W,
            Y,
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_goto_block_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex
    where
        T: GeneratingUnreachableOperations + duplication_optimization_reducer::Get + OutputGraph,
        W: ReduceGoto<X, Y, Z, Y>,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        VariableReducer::<V>::reduce_goto_3::<W, T, X, Y, Z>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
        )
        .base
    }
}

impl AssemblerOpInterfaceSimplifiedOptimizationReducer {
    #[inline]
    pub unsafe fn int32_sub_check_overflow_assembler(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32Pair> {
        V::<Word32Pair>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args::<
            32,
            SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            ExplicitTruncationReducer,
            (),
            (),
        >(
            this,
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const left),
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedSub,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn int32_mul_check_overflow_assembler(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32Pair> {
        V::<Word32Pair>::from_op_index(Self::reduce_if_reachable_overflow_checked_binop_args::<
            32,
            SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            ExplicitTruncationReducer,
            (),
            (),
        >(
            this,
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const left),
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const right),
            OverflowCheckedBinopOpKind::SignedMul,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word_ptr_shift_right_logical_explicit_truncation_reducer(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v::<
            Word64,
            SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            ExplicitTruncationReducer,
            (),
            (),
            (),
            (),
        >(
            this,
            Self::resolve_word64::<
                SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
                ExplicitTruncationReducer,
                (),
                (),
            >(this, &raw const left),
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn int32_abs_check_overflow(this: *mut Self, input: ConstOrV<Word32, u32>) -> V<Word32> {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_overflow_checked_unary::<32>(
            this,
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const input),
            OverflowCheckedUnaryOpKind::Abs,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_unsigned_div_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex {
        Self::word_binop_deopt_on_overflow_assembler(
            this,
            V::<Word>::from_v::<Word32>(Self::resolve_word32_simplified_optimization_reducer(this, &raw const left)),
            V::<Word>::from_v::<Word32>(Self::resolve_word32_simplified_optimization_reducer(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::UnsignedDiv,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn word32_unsigned_mod_deopt_on_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
        frame_state: V<EagerFrameState>,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> OpIndex {
        Self::word_binop_deopt_on_overflow_assembler(
            this,
            V::<Word>::from_v::<Word32>(Self::resolve_word32_simplified_optimization_reducer(this, &raw const left)),
            V::<Word>::from_v::<Word32>(Self::resolve_word32_simplified_optimization_reducer(this, &raw const right)),
            frame_state,
            WordBinopDeoptOnOverflowOpKind::UnsignedMod,
            WordRepresentation::word32(),
            feedback,
            mode,
        )
        .base
    }

    #[inline]
    pub unsafe fn bitcast_word32_pair_to_float64(
        this: *mut Self,
        high_word32: ConstOrV<Word32, u32>,
        low_word32: ConstOrV<Word32, u32>,
    ) -> V<Float64> {
        V::<Float64>::from_op_index(Self::reduce_if_reachable_bitcast_word32_pair_to_float64(
            this,
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const high_word32),
            Self::resolve_word32_simplified_optimization_reducer(this, &raw const low_word32),
        ))
    }

    #[inline]
    pub unsafe fn conditional_undefined(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: V<Undefined>,
        vfalse: V<Object>,
        hint: BranchHint,
    ) -> V<Object> {
        Self::select_3::<
            Undefined,
            Object,
            SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            ExplicitTruncationReducer,
            (),
            (),
            (),
            (),
        >(
            this,
            ConstOrV::<Word32, u32>::from_v(Self::resolve_word32_simplified_optimization_reducer(
                this,
                &raw const cond,
            )),
            vtrue,
            vfalse,
            V::<Object>::REP,
            hint,
            SelectOpImplementation::ForceBranch,
        )
    }

    #[inline]
    pub unsafe fn resolve_word32_simplified_optimization_reducer(
        this: *mut Self,
        v: *const ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
                ExplicitTruncationReducer,
                (),
                (),
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }
}

impl AssemblerOpInterfaceTurbolevEarlyLoweringReducer {
    #[inline]
    pub unsafe fn float64_is_hole(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(this, input, NumericKind::Float64Hole)
    }

    #[inline]
    pub unsafe fn float64_is_undefined(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(this, input, NumericKind::Float64Undefined)
    }

    #[inline]
    pub unsafe fn float64_is_undefined_or_hole(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(this, input, NumericKind::Float64UndefinedOrHole)
    }

    /// float64_is_smi returns true if {input} is an integer in smi range.
    #[inline]
    pub unsafe fn float64_is_smi(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(this, input, NumericKind::Smi)
    }

    #[inline]
    pub unsafe fn convert_uint32_to_number(this: *mut Self, input: V<Word32>) -> V<Number> {
        V::cast::<JSPrimitive>(Self::convert_untagged_to_js_primitive::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this,
            V::<Untagged>::from_v::<Word32>(input),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
            RegisterRepresentation::word32(),
            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
            CheckForMinusZeroMode::DontCheckForMinusZero,
        ))
    }

    #[inline]
    pub unsafe fn convert_int_ptr_to_number(this: *mut Self, input: V<Word64>) -> V<Number> {
        V::cast::<JSPrimitive>(Self::convert_untagged_to_js_primitive::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this,
            V::<Untagged>::from_v::<Word64>(input),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
            RegisterRepresentation::word_ptr(),
            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
            CheckForMinusZeroMode::DontCheckForMinusZero,
        ))
    }

    #[inline]
    pub unsafe fn convert_char_code_to_string(this: *mut Self, input: V<Word32>) -> V<String> {
        V::cast::<JSPrimitive>(Self::convert_untagged_to_js_primitive::<
            ValueNumberingReducer<Self>,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this,
            V::<Untagged>::from_v::<Word32>(input),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String,
            RegisterRepresentation::word32(),
            ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode,
            CheckForMinusZeroMode::DontCheckForMinusZero,
        ))
    }

    #[inline]
    pub unsafe fn change_int_ptr_to_float64(this: *mut Self, input: ConstOrV<Word64, usize>) -> V<Float64> {
        V::from_op_index(Self::reduce_if_reachable_change_word_representation_float_representation::<
            64,
            VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            ValueNumberingReducer<Self>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(
            this,
            Self::resolve_word64::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(this, &raw const input),
            ChangeOpKind::SignedToFloat,
            ChangeOpAssumption::NoAssumption,
            V::<Word64>::REP,
            V::<Float64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn store_fixed_array_element(
        this: *mut Self,
        array: V<FixedArray>,
        index: V<Word64>,
        value: V<Object>,
        write_barrier: WriteBarrierKind,
    ) {
        Self::store_optional_op_index::<
            VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            (),
            ValueNumberingReducer<Self>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this,
            array.base,
            OptionalOpIndex::from_op_index(index.base),
            value.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::any_tagged(),
            write_barrier,
            FixedArray::offset_of_data_start_fixed_array(),
            TAGGED_SIZE_LOG2 as u8,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn store_fixed_double_array_element(
        this: *mut Self,
        array: V<FixedDoubleArray>,
        index: V<Word64>,
        value: V<Float64>,
    ) {
        Self::store_optional_op_index::<
            VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>>,
            (),
            ValueNumberingReducer<Self>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            this,
            array.base,
            OptionalOpIndex::from_op_index(index.base),
            value.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::float64(),
            WriteBarrierKind::NoWriteBarrier,
            FixedDoubleArray::offset_of_data_start(),
            elements_kind_to_shift_size(ElementsKind::PACKED_DOUBLE_ELEMENTS) as u8,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn resolve_word32_turbolev_early_lowering_reducer(
        this: *mut Self,
        v: *const ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }
}

impl<T: Copy> AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>> {
    #[inline]
    pub unsafe fn word64_shift_right_arithmetic_2(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_3::<Word64>(
            this,
            Self::resolve_word64_word64(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word32_shift_right_logical_3(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word32>::from_op_index(Self::reduce_if_reachable_shift_3::<Word32>(
            this,
            Self::resolve_word32_word32(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            V::<Word32>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word64_shift_right_logical_3(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64>
    where
        T: GeneratingUnreachableOperations
            + OutputGraph
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + ReduceProjection,
        EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
    {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_3::<Word64>(
            this,
            Self::resolve_word64_word64(this, &raw const left),
            Self::resolve_word32_word32(this, &raw const right),
            ShiftOpKind::ShiftRightLogical,
            V::<Word64>::REP,
        ))
    }
}

impl AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer {
    #[inline]
    pub unsafe fn word64_shift_right_arithmetic_2(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            64,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            ValueNumberingReducer<Self>,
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
        >(
            this,
            Self::resolve_word64::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, &raw const left),
            Self::resolve_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn word_ptr_shift_right_arithmetic(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v_2::<
            64,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            ValueNumberingReducer<Self>,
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
        >(
            this,
            Self::resolve_word64::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, &raw const left),
            Self::resolve_word32(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn float32_is_finite(this: *mut Self, input: V<Float32>) -> V<Word32> {
        Self::float_is_wasm_lowering_reducer::<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >(this, V::<Float>::from_v::<Float32>(input), NumericKind::Finite, FloatRepresentation::float32())
    }

    #[inline]
    pub unsafe fn float64_is_finite(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>(
            this,
            input,
            NumericKind::Finite,
        )
    }

    #[inline]
    pub unsafe fn truncate_float64_to_uint64_overflow_to_min(
        this: *mut Self,
        input: ConstOrV<Float64, f64>,
    ) -> V<Word64> {
        V::from_op_index(Self::reduce_if_reachable_change_float_representation_word_representation::<
            64,
            EmitProjectionReducer<ValueNumberingReducer<Self>>,
            ValueNumberingReducer<Self>,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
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
        >(
            this,
            Self::resolve_float64::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, &raw const input),
            ChangeOpKind::UnsignedFloatTruncateOverflowToMin,
            ChangeOpAssumption::NoAssumption,
            V::<Float64>::REP,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_lazy_frame_state_context_shift_right_logical(
        this: *mut Self,
        frame_state: OptionalV<LazyFrameState>,
        context: V<Context>,
        args: *const AddArguments_16,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        if AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let compiling_builtins = matches!(
            PipelineData::pipeline_kind(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this))),
            TurboshaftPipelineKind::TSABuiltin
        );
        let mut arguments = rt::room!(SmallVector<OpIndex, 8>);
        CallDescriptorBuilder::arguments_to_vector::<AddArguments_16>(&raw mut arguments, args);
        let _arguments = rt::guard(&raw mut arguments);
        <SmallVector<OpIndex, 8>>::push_back(&raw mut arguments, context.base);
        let isolate =
            PipelineData::isolate(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this)));
        V::cast_if_needed::<Any>(Self::call_builtin_impl(
            this,
            isolate,
            builtin_call_descriptors::ShiftRightLogical::FUNCTION,
            frame_state,
            vector_of::<SmallVector<OpIndex, 8>, OpIndex>(&raw mut arguments).to_op_index_vector(),
            BuiltinDescriptor::<builtin_call_descriptors::ShiftRightLogical>::create(
                StubCallMode::CallCodeObject,
                Graph::graph_zone(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::output_graph(Self::asm(
                    this,
                ))),
                lazy_deopt_on_throw,
                !compiling_builtins,
            ),
            builtin_call_descriptors::ShiftRightLogical::EFFECTS,
        ))
    }

    /// trap_if and trap_if_not in Wasm code do not pass a frame state.
    #[inline]
    pub unsafe fn trap_if(this: *mut Self, condition: ConstOrV<Word32, u32>, trap_id: TrapId) {
        Self::reduce_if_reachable_trap_if_3::<
            ValueNumberingReducer<Self>,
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
            this, Self::resolve_word32(this, &raw const condition), OptionalV::<EagerFrameState>::new(), false, trap_id
        );
    }
}

impl AssemblerOpInterfaceDataViewLoweringReducerVariableReducer {
    #[inline]
    pub unsafe fn word_ptr_shift_right_arithmetic(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        V::<Word64>::from_op_index(Self::reduce_if_reachable_shift_v::<
            Word64,
            Self,
            EmitProjectionReducer<Self>,
            (),
            (),
            (),
            (),
        >(
            this,
            Self::resolve_word64::<Self, EmitProjectionReducer<Self>, (), ()>(this, &raw const left),
            Self::resolve_word32_3(this, &raw const right),
            ShiftOpKind::ShiftRightArithmetic,
            V::<Word64>::REP,
        ))
    }

    #[inline]
    pub unsafe fn store_data_view_element_assembler(
        this: *mut Self,
        object: V<Object>,
        storage: V<Word64>,
        index: V<Word64>,
        value: OpIndex,
        is_little_endian: ConstOrV<Word32, u32>,
        element_type: ExternalArrayType,
    ) {
        Self::reduce_if_reachable_store_data_view_element_assembler(
            this,
            object,
            storage,
            index,
            value,
            Self::resolve_word32_3(this, &raw const is_little_endian),
            element_type,
        );
    }

    #[inline]
    pub unsafe fn wasm_allocate_array(
        this: *mut Self,
        rtt: V<Map>,
        length: ConstOrV<Word32, u32>,
        array_type: *const ArrayType,
    ) -> V<WasmArray> {
        V::<WasmArray>::from_op_index(Self::reduce_if_reachable_wasm_allocate_array(
            this,
            rtt,
            Self::resolve_word32_3(this, &raw const length),
            array_type,
        ))
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd128_load_transform(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_simd128_load_transform::<
            V<Word64>,
            EmitProjectionReducer<Self>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3, args_4, args_5)
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_word64_add_sub128_binop_2(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        if AssemblerDataViewLoweringReducerVariableReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<Self>::reduce_word64_add_sub128_binop::<
            V<Word64>,
            EmitProjectionReducer<Self>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy> AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>> {
    #[inline]
    pub unsafe fn select_3<T_2: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: index::V<T_2>,
        vfalse: index::V<U>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> index::V<U>
    where
        T: GeneratingUnreachableOperations,
        W: ReduceOperationWith6Args<
                index::V<Word32>,
                index::V<T_2>,
                index::V<U>,
                ReduceSelectContinuation<V>,
                X,
                Y,
                Z,
                T2,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        index::V::from_op_index(Self::reduce_if_reachable_select_v::<T_2, U, V, W, X, Y, Z, T2>(
            this,
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const cond),
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn word32_select_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        cond: ConstOrV<Word32, u32>,
        vtrue: ConstOrV<Word32, u32>,
        vfalse: ConstOrV<Word32, u32>,
    ) -> index::V<Word32>
    where
        T: GeneratingUnreachableOperations,
        V: ReduceOperationWith6Args<
                index::V<Word32>,
                index::V<Word32>,
                index::V<Word32>,
                ReduceSelectContinuation<U>,
                W,
                X,
                Y,
                Z,
                (),
                (),
            >,
        Self: Resolve<Word32, u32>,
    {
        Self::select_3::<Word32, Word32, U, V, W, X, Y, Z>(
            this,
            ConstOrV::<Word32, u32>::from_v(<Self as Resolve<Word32, u32>>::resolve(this, &raw const cond)),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const vtrue),
            <Self as Resolve<Word32, u32>>::resolve(this, &raw const vfalse),
            RegisterRepresentation::word32(),
            BranchHint::None,
            SelectOpImplementation::Any,
        )
    }
}

impl AssemblerOpInterfaceWasmInJSInliningReducer {
    #[inline]
    pub unsafe fn resolve_word32_wasm_in_js_inlining_reducer(
        this: *mut Self,
        v: *const ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                ValueNumberingReducer<Self>,
                EmitProjectionReducer<ValueNumberingReducer<Self>>,
                WasmInJSInliningReducer,
                AssemblerWasmInJSInliningReducer,
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }
}

impl AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer {
    #[inline]
    pub unsafe fn float32_is_finite(this: *mut Self, input: V<Float32>) -> V<Word32> {
        Self::float_is::<Self, EmitProjectionReducer<Self>, (), (), (), ()>(
            this,
            V::<Float>::from_v::<Float32>(input),
            NumericKind::Finite,
            FloatRepresentation::float32(),
        )
    }

    #[inline]
    pub unsafe fn float64_is_finite(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<Self, EmitProjectionReducer<Self>, (), (), (), ()>(this, input, NumericKind::Finite)
    }

    #[inline]
    pub unsafe fn float64_is_nan_select_lowering_reducer(this: *mut Self, input: V<Float64>) -> V<Word32> {
        Self::float64_is_2::<Self, EmitProjectionReducer<Self>, (), (), (), ()>(this, input, NumericKind::NaN)
    }
}

impl AssemblerOpInterfaceBlockInstrumentationReducer {
    #[inline]
    pub unsafe fn resolve_word32_block_instrumentation_reducer(
        this: *mut Self,
        v: *const ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        if (*v).is_constant_2() {
            Self::word32_constant::<
                LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<Self>>>,
                BlockInstrumentationReducer,
                (),
                (),
            >(this, ConstOrV::<Word32, u32>::constant_value(v))
        } else {
            (*v).value_2()
        }
    }
}

impl AssemblerOpInterfaceWasmRevecReducer {
    #[inline(always)]
    pub unsafe fn reduce_if_reachable_load_assembler(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        if AssemblerWasmRevecReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_load_2::<Self, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline(always)]
    pub unsafe fn reduce_if_reachable_simd256_load_transform(
        this: *mut Self,
        args: V<Word64>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        if AssemblerWasmRevecReducer::generating_unreachable_operations(Self::asm(this)) {
            return OpIndex::invalid();
        }
        UniformReducerAdapter::<EmitProjectionReducer<Self>>::reduce_simd256_load_transform_2::<
            V<Word64>,
            Self,
            EmitProjectionReducer<Self>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), args, args_2, args_3, args_4, args_5)
    }
}

impl<T: Copy> AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>> {
    #[inline]
    pub unsafe fn trap_if(this: *mut Self, condition: ConstOrV<Word32, u32>, trap_id: TrapId)
    where
        Self: ReduceIfReachableTrapIf,
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<ConstantOp>,
    {
        <Self as ReduceIfReachableTrapIf>::reduce_if_reachable_trap_if(
            this,
            Self::resolve_word32_3(this, &raw const condition),
            OptionalV::<EagerFrameState>::new(),
            false,
            trap_id,
        );
    }
}

impl AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer {
    #[inline]
    pub unsafe fn store_element<Base: Copy>(
        this: *mut Self,
        object: V<Base>,
        access: *const ElementAccess,
        index: ConstOrV<Word64, usize>,
        value: V<Any>,
        is_array_buffer: bool,
        maybe_initializing_or_transitioning: bool,
    ) {
        let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
        if is_array_buffer {
            kind = LoadOpKind::not_load_eliminable(&raw mut kind);
        }
        let rep = MemoryRepresentation::from_machine_type((*access).machine_type);
        Self::store_optional_op_index::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            (),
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
        >(
            this,
            object.base,
            OptionalOpIndex::from_op_index(
                Self::resolve_word64::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, &raw const index)
                .base,
            ),
            value.base,
            kind,
            rep,
            (*access).write_barrier_kind,
            (*access).header_size,
            rep.size_in_bytes_log2(),
            maybe_initializing_or_transitioning,
            TRUSTED_POINTER_NULL_TAG,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Int32AddCheckOverflow<U, V, W, X>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations,
    V: ReduceOperationWith4ArgsWord<index::V<Word32>, ReduceOverflowCheckedBinopContinuation<U>, W, X>,
    Self: Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn int32_add_check_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32Pair> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::int32_add_check_overflow_3::<U, V, W, X>(
            this, left, right,
        )
    }
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Int32AddCheckOverflow<(), (), (), ()>: int32_add_check_overflow(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32Pair> = Self::int32_add_check_overflow_2::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Int32AddCheckOverflow<(), (), (), ()>: int32_add_check_overflow(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32Pair> = Self::int32_add_check_overflow_2::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

impl<T: Copy, U: Copy> Shift<U> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    Self: Resolve<Word32, u32> + Word32Constant + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn shift(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>::shift::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1_2>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>,
            GraphEmitter<StackBottom<T, List1_2>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

impl<T: Copy, U: Copy> Shift<U> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    Self: Resolve<Word32, u32> + Word32Constant + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn shift(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::shift::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1>>>,
            GraphEmitter<StackBottom<T, List1>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Shift<()>: shift(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::shift::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

impl<T: Copy, U: Copy> ShiftRightArithmetic<U>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn shift_right_arithmetic(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>::shift_right_arithmetic::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1_2>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>,
            GraphEmitter<StackBottom<T, List1_2>>,
        >(this, left, right, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

impl<T: Copy, U: Copy> ShiftRightArithmetic<U>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn shift_right_arithmetic(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::shift_right_arithmetic::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1>>>,
            GraphEmitter<StackBottom<T, List1>>,
        >(this, left, right, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as ShiftRightArithmetic<()>: shift_right_arithmetic(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_arithmetic::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Word32ShiftRightArithmetic: word32_shift_right_arithmetic(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_arithmetic::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Word32ShiftRightArithmetic: word32_shift_right_arithmetic(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_arithmetic::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceWasmInJSInliningReducer as Word32ShiftRightArithmetic: word32_shift_right_arithmetic(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_arithmetic_2::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as Word32ShiftRightArithmetic: word32_shift_right_arithmetic(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_arithmetic_2::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceSimplifiedOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceWasmInJSInliningReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, AssemblerLoopPeelingReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, AssemblerMachineOptimizationReducerBranchEliminationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as ShiftRightLogical: shift_right_logical(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceSimplifiedOptimizationReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceWasmInJSInliningReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical_2);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Word32ShiftRightLogical: word32_shift_right_logical(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_right_logical::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

impl<T: Copy> Word32ShiftRightLogical
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + ReduceProjection,
    EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
{
    #[inline(always)]
    unsafe fn word32_shift_right_logical(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>::word32_shift_right_logical_3(this, left, right)
    }
}

impl<T: Copy> Word32ShiftLeft for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    Self: ReduceIfReachableShift<Word32, V<Word32>> + Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn word32_shift_left(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::word32_shift_left(this, left, right)
    }
}

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as Word32ShiftLeft: word32_shift_left(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_left);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Word32ShiftLeft: word32_shift_left(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_left_3::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Word32ShiftLeft: word32_shift_left(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_left_3::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Word32ShiftLeft: word32_shift_left(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>) -> V<Word32> = Self::word32_shift_left_3::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

impl<T: Copy> Word32ShiftLeft for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + ReduceProjection,
    EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
{
    #[inline(always)]
    unsafe fn word32_shift_left(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>::word32_shift_left_2(
            this, left, right,
        )
    }
}

impl<T: Copy> WordPtrShiftLeft for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    Self: ReduceIfReachableShift<Word64, V<Word64>> + Resolve<Word64, usize> + Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn word_ptr_shift_left(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::word_ptr_shift_left(this, left, right)
    }
}

rt::forward!(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer as WordPtrShiftLeft: word_ptr_shift_left(this: *mut Self, left: ConstOrV<Word64, usize>, right: ConstOrV<Word32, u32>) -> V<Word64> = Self::word_ptr_shift_left);

rt::forward!(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer as WordPtrShiftLeft: word_ptr_shift_left(this: *mut Self, left: ConstOrV<Word64, usize>, right: ConstOrV<Word32, u32>) -> V<Word64> = Self::word_ptr_shift_left);

rt::forward!(AssemblerOpInterfaceMaglevAssertTypesReducer as WordPtrShiftLeft: word_ptr_shift_left(this: *mut Self, left: ConstOrV<Word64, usize>, right: ConstOrV<Word32, u32>) -> V<Word64> = Self::word_ptr_shift_left);

impl<T: Copy> WordPtrShiftLeft for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + ReduceProjection,
    EmitProjectionReducer<Self>: Asm_2<T> + WrapInTupleIfNeeded_2<ConstantOp> + WrapInTupleIfNeeded_2<MakeTupleOp>,
{
    #[inline(always)]
    unsafe fn word_ptr_shift_left(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1GraphEmitter>>>>::word_ptr_shift_left_2(
            this, left, right,
        )
    }
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

impl<T: Copy, U: Copy> RotateRight<U> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn rotate_right(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>::rotate_right::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1_2>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>,
            GraphEmitter<StackBottom<T, List1_2>>,
        >(this, left, right, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

impl<T: Copy, U: Copy> RotateRight<U> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    ValueNumberingReducer<Self>: value_numbering_reducer::Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<Self>>:
        Asm<T> + WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    Self: Word32Constant + Resolve<Word32, u32> + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn rotate_right(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::rotate_right::<
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>>,
            T,
            GraphEmitter<StackBottom<T, List1>>,
            ReducerBase<GraphEmitter<StackBottom<T, List1>>>,
            GraphEmitter<StackBottom<T, List1>>,
        >(this, left, right, rep)
    }
}

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as RotateRight<()>: rotate_right(this: *mut Self, left: V<Word>, right: ConstOrV<Word32, u32>, rep: WordRepresentation) -> V<Word> = Self::rotate_right::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> TaggedBitcast<U, V, W, X, Y, Z>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations,
    V: ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<U>, W, X, Y, Z, (), ()>,
{
    #[inline(always)]
    unsafe fn tagged_bitcast(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::tagged_bitcast::<U, V, W, X, Y, Z>(
            this, input, from, to, kind,
        )
    }
}

impl<T: Copy> TaggedBitcast<(), (), (), (), (), ()>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>
where
    T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<TaggedBitcastOp>,
{
    #[inline(always)]
    unsafe fn tagged_bitcast(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>::tagged_bitcast::<
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>,
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>>,
            (),
            (),
            (),
            (),
        >(this, input, from, to, kind)
    }
}

rt::forward!(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer as TaggedBitcast<(), (), (), (), (), ()>: tagged_bitcast(this: *mut Self, input: OpIndex, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> OpIndex = Self::tagged_bitcast_op_index_3::<GrowableStacksReducer>);

rt::forward!(AssemblerOpInterfaceMaglevAssertTypesReducer as TaggedBitcast<(), (), (), (), (), ()>: tagged_bitcast(this: *mut Self, input: OpIndex, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> OpIndex = Self::tagged_bitcast_op_index_3::<StoreStoreEliminationReducer<WasmJSLoweringReducer>>);

pub trait TaggedBitcast<T, U, V, W, X, Y>: Sized {
    unsafe fn tagged_bitcast(
        this: *mut Self,
        input: OpIndex,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> OpIndex;
}

rt::forward!(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer as BitcastHeapObjectToWordPtr: bitcast_heap_object_to_word_ptr(this: *mut Self, input: V<HeapObject>) -> V<Word64> = Self::bitcast_heap_object_to_word_ptr_2::<(), ()>);

impl<T: Copy> BitcastHeapObjectToWordPtr
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>
where
    T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<TaggedBitcastOp>,
{
    #[inline(always)]
    unsafe fn bitcast_heap_object_to_word_ptr(this: *mut Self, input: V<HeapObject>) -> V<Word64> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>::bitcast_heap_object_to_word_ptr_2::<(), ()>(this, input)
    }
}

rt::forward!(AssemblerOpInterfaceMaglevAssertTypesReducer as BitcastHeapObjectToWordPtr: bitcast_heap_object_to_word_ptr(this: *mut Self, input: V<HeapObject>) -> V<Word64> = Self::bitcast_heap_object_to_word_ptr_2::<(), ()>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as BitcastWord32ToSmi<(), (), (), (), (), ()>: bitcast_word32_to_smi(this: *mut Self, input: V<Word32>) -> V<Smi> = Self::bitcast_word32_to_smi_word32_2::<(), (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Float32IsFinite: float32_is_finite(this: *mut Self, input: V<Float32>) -> V<Word32> = Self::float32_is_finite);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as Float32IsFinite: float32_is_finite(this: *mut Self, input: V<Float32>) -> V<Word32> = Self::float32_is_finite);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Float64IsFinite: float64_is_finite(this: *mut Self, input: V<Float64>) -> V<Word32> = Self::float64_is_finite);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as Float64IsFinite: float64_is_finite(this: *mut Self, input: V<Float64>) -> V<Word32> = Self::float64_is_finite);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Float64IsNan: float64_is_nan(this: *mut Self, input: V<Float64>) -> V<Word32> = Self::float64_is_nan::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as Float64IsNan: float64_is_nan(this: *mut Self, input: V<Float64>) -> V<Word32> = Self::float64_is_nan_select_lowering_reducer);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as ConvertUntaggedToJsPrimitive<(), (), (), (), (), ()>: convert_untagged_to_js_primitive(this: *mut Self, input: V<Untagged>, kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, input_rep: RegisterRepresentation, input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation, minus_zero_mode: CheckForMinusZeroMode) -> V<JSPrimitive> = Self::convert_untagged_to_js_primitive_untagged::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>);

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as ConvertUntaggedToJsPrimitive<(), (), (), (), (), ()>: convert_untagged_to_js_primitive(this: *mut Self, input: V<Untagged>, kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, input_rep: RegisterRepresentation, input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation, minus_zero_mode: CheckForMinusZeroMode) -> V<JSPrimitive> = Self::convert_untagged_to_js_primitive::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ConvertUntaggedToJsPrimitive<U, V, W, X, Y, Z>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations,
    V: ReduceOperationWith5ArgsJsPrimitiveKind<
            index::V<Untagged>,
            ReduceConvertUntaggedToJSPrimitiveContinuation<U>,
            W,
            X,
            Y,
            Z,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn convert_untagged_to_js_primitive(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> index::V<JSPrimitive> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::convert_untagged_to_js_primitive::<
            U,
            V,
            W,
            X,
            Y,
            Z,
        >(this, input, kind, input_rep, input_interpretation, minus_zero_mode)
    }
}

pub trait ConvertUntaggedToJsPrimitive<T, U, V, W, X, Y>: Sized {
    unsafe fn convert_untagged_to_js_primitive(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> index::V<JSPrimitive>;
}

pub trait Word32ShiftLeft: Sized {
    unsafe fn word32_shift_left(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>;
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, (), ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer>);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, (), ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, (), AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Store: store(this: *mut Self, base: OpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, offset: i32, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) = Self::store_i32::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, (), ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

pub trait ShiftRightLogical: Sized {
    unsafe fn shift_right_logical(
        this: *mut Self,
        left: V<Word>,
        right: ConstOrV<Word32, u32>,
        rep: WordRepresentation,
    ) -> V<Word>;
}

impl<T: Copy> LoadMapField for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>
where
    T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<LoadExternalPointerOp>,
    Self: ShiftRightLogical + Load,
{
    #[inline(always)]
    unsafe fn load_map_field(this: *mut Self, object: V<Object>, shared_base: SharedFlag) -> V<Map> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>::load_map_field(
            this,
            object,
            shared_base,
        )
    }
}

impl<T: Copy> LoadInstanceTypeField
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>
where
    T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<Self>: Asm<T> + WrapInTupleIfNeeded<LoadExternalPointerOp>,
    Self: ShiftRightLogical + Load,
{
    #[inline(always)]
    unsafe fn load_instance_type_field(this: *mut Self, map: V<Map>) -> V<Word32> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1ReducerBase>>>>::load_instance_type_field(
            this, map,
        )
    }
}

pub trait StoreFieldImpl<Base>: Sized {
    unsafe fn store_field_impl(
        this: *mut Self,
        object: V<Base>,
        access: *const FieldAccess,
        value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    );
}

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as StoreFieldImpl<HeapObject>: store_field_impl(this: *mut Self, object: V<HeapObject>, access: *const FieldAccess, value: V<Any>, maybe_initializing_or_transitioning: bool) = Self::store_field_impl_2::<HeapObject>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as StoreFieldImpl<WasmContinuationObject>: store_field_impl(this: *mut Self, object: V<WasmContinuationObject>, access: *const FieldAccess, value: V<Any>, maybe_initializing_or_transitioning: bool) = Self::store_field_impl_2::<WasmContinuationObject>);

impl<T: Copy> StoreFieldImpl<T> for AssemblerOpInterfaceTurbolevEarlyLoweringReducer {
    #[inline(always)]
    unsafe fn store_field_impl(
        this: *mut Self,
        object: V<T>,
        access: *const FieldAccess,
        value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_field_impl::<
            T,
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(this, object, access, value, maybe_initializing_or_transitioning)
    }
}

impl<T: Copy> StoreFieldImpl<T> for AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer {
    #[inline(always)]
    unsafe fn store_field_impl(
        this: *mut Self,
        object: V<T>,
        access: *const FieldAccess,
        value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) {
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::store_field_impl::<
            T,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
            (),
            (),
        >(this, object, access, value, maybe_initializing_or_transitioning)
    }
}

impl<T: Copy> StoreFieldImpl<T> for AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn store_field_impl(
        this: *mut Self,
        object: V<T>,
        access: *const FieldAccess,
        value: V<Any>,
        maybe_initializing_or_transitioning: bool,
    ) {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_field_impl::<
            T,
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
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(this, object, access, value, maybe_initializing_or_transitioning)
    }
}

impl<T: Copy, U: Copy, V: Copy> Allocate<HeapObject, U, V>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>
where
    T: GeneratingUnreachableOperations,
    V: ReduceOperationWith3ArgsWord64<index::V<Word64>, ReduceAllocateContinuation<U>, (), (), (), (), (), ()>,
    Self: Resolve<Word64, usize>,
{
    #[inline(always)]
    unsafe fn allocate(
        this: *mut Self,
        size: ConstOrV<Word64, usize>,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized<HeapObject> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1>>>>::allocate::<
            HeapObject,
            U,
            V,
            (),
            (),
            (),
            (),
        >(this, size, type_, alignment)
    }
}

impl<T: Copy, U: Copy> Allocate<T, (), ()>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, List1ReducerBase>>>>
where
    U: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
    EmitProjectionReducer<Self>: Asm<U> + WrapInTupleIfNeeded<AllocateOp>,
    Self: Resolve<Word64, usize>,
{
    #[inline(always)]
    unsafe fn allocate(
        this: *mut Self,
        size: ConstOrV<Word64, usize>,
        type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> Uninitialized<T> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, List1ReducerBase>>>>::allocate::<
            T,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, List1ReducerBase>>>>,
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, List1ReducerBase>>>>>,
            (),
            (),
            (),
            (),
        >(this, size, type_, alignment)
    }
}

impl<T: Copy, U: Copy> CallWithInner<SmallVector<OpIndex, 1>, V<String>, *const V<String>, ()>
    for WasmCallBuiltinThroughJumptableClosure<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
{
    #[inline(always)]
    unsafe fn call(ret: *mut SmallVector<OpIndex, 1>, this: *const Self, as_: V<String>) {
        WasmCallBuiltinThroughJumptableClosure::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call(ret, this, as_)
    }
}

rt::forward!(AssemblerOpInterfaceAssertTypesReducer as FrameState<AnyFrameState>: frame_state(this: *mut Self, inputs: ConstVector<OpIndex>, inlined: bool, data: *const FrameStateData) -> V<AnyFrameState> = Self::frame_state_2::<AnyFrameState, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>);

rt::forward!(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer as FrameState<AnyFrameState>: frame_state(this: *mut Self, inputs: ConstVector<OpIndex>, inlined: bool, data: *const FrameStateData) -> V<AnyFrameState> = Self::frame_state_2::<AnyFrameState, StackCheckLoweringReducer<GrowableStacksReducer>, ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>, (), ()>);

impl<T: Copy> FrameState<T> for AssemblerOpInterfaceMaglevAssertTypesReducer {
    #[inline(always)]
    unsafe fn frame_state(
        this: *mut Self,
        inputs: ConstVector<OpIndex>,
        inlined: bool,
        data: *const FrameStateData,
    ) -> V<T> {
        AssemblerOpInterfaceMaglevAssertTypesReducer::frame_state_2::<
            T,
            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
            ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            (),
            (),
        >(this, inputs, inlined, data)
    }
}

rt::forward!(AssemblerOpInterfaceTypedOptimizationsReducer as FrameState<AnyFrameState>: frame_state(this: *mut Self, inputs: ConstVector<OpIndex>, inlined: bool, data: *const FrameStateData) -> V<AnyFrameState> = Self::frame_state_2::<AnyFrameState, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, AssemblerTypedOptimizationsReducer, (), EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmRevecReducer as FrameState<AnyFrameState>: frame_state(this: *mut Self, inputs: ConstVector<OpIndex>, inlined: bool, data: *const FrameStateData) -> V<AnyFrameState> = Self::frame_state_2::<AnyFrameState, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, AssemblerOpInterfaceWasmRevecReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, (), (), (), (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy> PhiOpIndex<U, V, W>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>
where
    T: GeneratingUnreachableOperations,
    RequiredOptimizationReducer<U>: ReducePhi<V, W>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, List1_2>>>>::phi_op_index::<U, V, W>(
            this, inputs, rep,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<BigInt, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<BigInt>>) -> index::V<BigInt> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_bigint::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Boolean, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<Boolean>>) -> index::V<Boolean> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_boolean::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Object, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<Object>>) -> index::V<Object> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_object::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<String, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<String>>) -> index::V<String> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_string::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Union<HeapNumber, Undefined>, V>
    for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(
        this: *mut Self,
        inputs: *const Vector<index::V<Union<HeapNumber, Undefined>>>,
    ) -> index::V<Union<HeapNumber, Undefined>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_heap_number::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Number, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<Number>>) -> index::V<Number> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_number::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Float64, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<Float64>>) -> index::V<Float64> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi_float64::<V>(this, inputs)
    }
}

impl<T: Copy, U: Copy, V: Copy> Phi<Word32, V> for AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
where
    T: GeneratingUnreachableOperations,
    Self: PhiOpIndex<V, (), ()>,
{
    #[inline(always)]
    unsafe fn phi(this: *mut Self, inputs: *const Vector<index::V<Word32>>) -> index::V<Word32> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::phi::<V>(this, inputs)
    }
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, BlockOriginTrackingReducer, AssemblerTurbolevEarlyLoweringReducer>);

rt::forward!(AssemblerOpInterfaceAssertTypesReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, (), ()>);

rt::forward!(AssemblerOpInterfaceBlockInstrumentationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<BlockInstrumentationReducer, LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>>, (), ()>);

rt::forward!(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>, StackCheckLoweringReducer<GrowableStacksReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<IfElseCascadeToSwitchReducer, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, AssemblerIfElseCascadeToSwitchReducer>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LateEscapeAnalysisReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer>);

rt::forward!(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceLoopOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LoopOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLoopOptimizationReducer, List1ReducerBase>>, AssemblerLoopOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LoopPeelingReducerStackBottom, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, AssemblerLoopPeelingReducerMachineOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<LoopStackCheckElisionReducer<LoopUnrollingReducer>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, AssemblerMachineOptimizationReducerValueNumberingReducer>);

rt::forward!(AssemblerOpInterfaceMaglevAssertTypesReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>);

rt::forward!(AssemblerOpInterfaceTypedOptimizationsReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<TypedOptimizationsReducer, TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>);

rt::forward!(AssemblerOpInterfaceWasmInJSInliningReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<WasmInJSInliningReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>, WasmInJSInliningReducer, AssemblerWasmInJSInliningReducer>);

rt::forward!(AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceWasmRevecReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<WasmRevecReducer, EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>, (), ()>);

rt::forward!(AssemblerOpInterfaceWasmShuffleReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<WasmShuffleReducer, AssemblerOpInterfaceWasmShuffleReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceGraphVisitorGraphVisitor as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>, AssemblerOpInterfaceGraphVisitorGraphVisitor, (), ()>);

rt::forward!(AssemblerOpInterfaceGraphVisitorReschedulingReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>, AssemblerOpInterfaceGraphVisitorReschedulingReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, ()>);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto_3::<LateEscapeAnalysisReducerValueNumberingReducer, BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto_3::<LoopStackCheckElisionReducerReducerBase, BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto_3::<MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>, BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Goto: goto(this: *mut Self, destination: *mut Block) = Self::goto_3::<WasmLoweringReducer<StringEscapeAnalysisReducer>, VariableReducerMachineOptimizationReducerSelectLoweringReducer, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

rt::forward!(AssemblerOpInterfaceSimplifiedOptimizationReducer as CommentStr: comment(this: *mut Self, message: *const i8) = Self::comment::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as CommentStr: comment(this: *mut Self, message: *const i8) = Self::comment::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>);

pub trait CommentStr: Sized {
    unsafe fn comment(this: *mut Self, message: *const i8);
}

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Comment: comment(this: *mut Self, message: *const string) = Self::comment_string);

pub trait Comment: Sized {
    unsafe fn comment(this: *mut Self, message: *const string);
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_turbolev_early_lowering_reducer);

rt::forward!(AssemblerOpInterfaceSimplifiedOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_simplified_optimization_reducer);

rt::forward!(AssemblerOpInterfaceBlockInstrumentationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_block_instrumentation_reducer);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32);

rt::forward!(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_3);

rt::forward!(AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_3);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_3);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_3);

rt::forward!(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_3);

rt::forward!(AssemblerOpInterfaceWasmInJSInliningReducer as Resolve<Word32, u32>: resolve(this: *mut Self, v: *const ConstOrV<Word32, u32>) -> V<Word32> = Self::resolve_word32_wasm_in_js_inlining_reducer);

pub trait BindWithAssembler<T, U, V, W, X>: Sized {
    unsafe fn bind(this: *mut Self, assembler: *mut T, bind_location: SourceLocation) -> U;
}

pub trait ResolveAll<T, U, ConstOrValues, V>: Sized {
    unsafe fn resolve_all(assembler: Self, const_or_values: T) -> U;
}

pub trait ReduceWordBinop<T, U, V, W, X, Y, Z>: Sized {
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>;
}

pub trait ReduceStore<T, U, V, W>: Sized {
    unsafe fn reduce_store(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> T;
}

pub trait ReduceFloatIs: Sized {
    unsafe fn reduce_float_is(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32>;
}

pub trait ReduceConvertUntaggedToJsPrimitive: Sized {
    unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive>;
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, V<Float64>>: reduce_if_reachable_change(this: *mut Self, args: V<Float64>, args_2: ChangeOpKind, args_3: ChangeOpAssumption, args_4: FloatRepresentation, args_5: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_change_float_representation_word_representation::<64, VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, BlockOriginTrackingReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>);

impl<const N: usize>
    ReduceIfReachableChange<FloatWithBits<N>, FloatRepresentation, WordRepresentation, V<FloatWithBits<N>>>
    for AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reduce_if_reachable_change_float_representation_word_representation::<N, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, FloatRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceTurbolevEarlyLoweringReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::reduce_if_reachable_change_word_representation_float_representation::<N, VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, BlockOriginTrackingReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, FloatRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reduce_if_reachable_change_word_representation_float_representation::<N, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceTurbolevEarlyLoweringReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::reduce_if_reachable_change_2::<
            N,
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceIfElseCascadeToSwitchReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            AssemblerIfElseCascadeToSwitchReducer,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::reduce_if_reachable_change_2::<
            N,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::reduce_if_reachable_change_2::<
            N,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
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
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::reduce_if_reachable_change_2::<
            N,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::reduce_if_reachable_change_2::<
            N,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >,
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    ReduceIfReachableChange<WordWithBits<N>, WordRepresentation, WordRepresentation, V<WordWithBits<N>>>
    for AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_change(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reduce_if_reachable_change_2::<
            N,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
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
        >(this, args, args_2, args_3, args_4, args_5)
    }
}

rt::forward!(AssemblerOpInterfaceTurbolevEarlyLoweringReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceIfElseCascadeToSwitchReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>, AssemblerIfElseCascadeToSwitchReducer, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>, (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer>);

rt::forward!(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, AssemblerLoopPeelingReducerMachineOptimizationReducer, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, AssemblerLoopPeelingReducerMachineOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, (), BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>, (), (), ()>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, AssemblerMachineOptimizationReducerBranchEliminationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, AssemblerMachineOptimizationReducerBranchEliminationReducer>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, AssemblerMachineOptimizationReducerValueNumberingReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), (), (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer as ReduceIfReachableWordBinop<Word, V<Word>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word>, args_2: V<Word>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_word::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, (), (), (), (), ()>);

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceTurbolevEarlyLoweringReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::reduce_if_reachable_word_binop_2::<
            N,
            MachineOptimizationReducerGraphEmitter,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceIfElseCascadeToSwitchReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::reduce_if_reachable_word_binop_2::<
            N,
            MachineOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            >,
            (),
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            (),
            (),
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            (),
            (),
            (),
            (),
            (),
        >(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::reduce_if_reachable_word_binop_2::<
            N,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                >,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
            (),
            List1GraphVisitor,
            (),
            (),
            (),
            (),
            (),
        >(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, (), (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, (), (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer as ReduceIfReachableWordBinop<Word64, V<Word64>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word64>, args_2: V<Word64>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<64, InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, (), (), (), (), (), (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, (), (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, (), ()>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>, (), (), (), (), (), (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>, (), (), (), (), (), (), (), (), (), ()>);

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, (), (), (), EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, (), (), ()>);

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::reduce_if_reachable_word_binop_2::<
            N,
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
        >(this, args, args_2, args_3, args_4)
    }
}

rt::forward!(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer as ReduceIfReachableWordBinop<Word32, V<Word32>>: reduce_if_reachable_word_binop(this: *mut Self, args: V<Word32>, args_2: V<Word32>, args_3: WordBinopOpKind, args_4: WordRepresentation) -> OpIndex = Self::reduce_if_reachable_word_binop_2::<32, MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>, (), (), (), (), (), (), (), (), (), ()>);

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::reduce_if_reachable_word_binop_2::<
            N,
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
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
        >(this, args, args_2, args_3, args_4)
    }
}

impl<const N: usize> ReduceIfReachableWordBinop<WordWithBits<N>, V<WordWithBits<N>>>
    for AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
{
    #[inline(always)]
    unsafe fn reduce_if_reachable_word_binop(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reduce_if_reachable_word_binop_2::<
            N,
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
        >(this, args, args_2, args_3, args_4)
    }
}

impl AssemblerTurbolevEarlyLoweringReducer {
    /// Insert a new Block between {source} and {destination}, in order to maintain
    /// the split-edge form.
    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        Object,
                        BlockOriginTrackingReducer,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        BlockOriginTrackingReducer,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        Object,
                        BlockOriginTrackingReducer,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        BlockOriginTrackingReducer,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::goto::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            BlockOriginTrackingReducer,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerSimplifiedOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
        >::bind_2::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
            Self,
            List1,
            (),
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
            rt::base_after::<AssemblerData, _, ExplicitTruncationReducer>(this)
                as *mut VariableReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >,
            block,
        );
        true
    }
}

impl AssemblerAssertTypesReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<AssertTypesReducer>::bind::<
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceAssertTypesReducer::catch_block_begin_assert_types_reducer(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceAssertTypesReducer::goto::<
                        AssertTypesReducer,
                        EmitProjectionReducer<
                            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                        >,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceAssertTypesReducer::catch_block_begin_assert_types_reducer(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceAssertTypesReducer::goto::<
                        AssertTypesReducer,
                        EmitProjectionReducer<
                            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                        >,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceAssertTypesReducer::goto::<
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerBlockInstrumentationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<BlockInstrumentationReducer>::bind::<
            BlockInstrumentationReducer,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceBlockInstrumentationReducer::catch_block_begin::<
                        BlockInstrumentationReducer,
                        Any,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceBlockInstrumentationReducer::goto::<
                        BlockInstrumentationReducer,
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
                            >,
                        >,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceBlockInstrumentationReducer::catch_block_begin::<
                        BlockInstrumentationReducer,
                        Any,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceBlockInstrumentationReducer::goto::<
                        BlockInstrumentationReducer,
                        LoadStoreSimplificationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>,
                            >,
                        >,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceBlockInstrumentationReducer::goto::<
            BlockInstrumentationReducer,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphVisitor>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphVisitor>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            Self,
            List1GraphVisitor,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::catch_block_begin::<
                        UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        Object,
                        Self,
                        List1GraphVisitor,
                        List1GraphVisitor,
                        DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::goto::<
                        DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        StackCheckLoweringReducer<GrowableStacksReducer>,
                        Self,
                        List1GraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::catch_block_begin::<
                        UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        Object,
                        Self,
                        List1GraphVisitor,
                        List1GraphVisitor,
                        DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::goto::<
                        DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                        StackCheckLoweringReducer<GrowableStacksReducer>,
                        Self,
                        List1GraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::goto::<
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            Self,
            List1GraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerIfElseCascadeToSwitchReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1_2>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_2>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<IfElseCascadeToSwitchReducer>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
            Self,
            List1_2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                        Object,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        (),
                        IfElseCascadeToSwitchReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                        IfElseCascadeToSwitchReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                        Object,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        (),
                        IfElseCascadeToSwitchReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                        IfElseCascadeToSwitchReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
            IfElseCascadeToSwitchReducer,
            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
            GraphEmitter<StackBottom<Self, List1_2>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphVisitor>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphVisitor>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::bind::<
            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
            Self,
            List1GraphVisitor,
            Self,
            List1GraphVisitor,
            (),
            List1GraphVisitor,
            (),
            Self,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
            Self,
            List1GraphVisitor,
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1GraphVisitor>>,
                        (),
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        Self,
                        List1GraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1GraphVisitor>>,
                        (),
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        Self,
                        List1GraphVisitor,
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
            LateEscapeAnalysisReducerValueNumberingReducer,
            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLateEscapeAnalysisReducerValueNumberingReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitorMachineOptimizationReducer::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            Self,
            List1,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::goto::<
                        LateEscapeAnalysisReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                    >,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::goto::<
                        LateEscapeAnalysisReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                    >,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::goto::<
            LateEscapeAnalysisReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<Self, List1>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLateLoadEliminationReducerMachineOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::goto::<
                        LateLoadEliminationReducerMachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::goto::<
                        LateLoadEliminationReducerMachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::goto::<
            LateLoadEliminationReducerMachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            GraphEmitter<StackBottom<Self, List1>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            LoadStoreSimplificationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                >,
            >,
        >::bind_2::<Self, List1ReducerBase, (), ()>(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::catch_block_begin_3(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::goto::<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::catch_block_begin_3(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::goto::<LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>, AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::goto::<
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
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLoopOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LoopOptimizationReducer>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
            Self,
            List1ReducerBase,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoopOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopOptimizationReducer::goto::<
                        LoopOptimizationReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoopOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>>,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopOptimizationReducer::goto::<
                        LoopOptimizationReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoopOptimizationReducer::goto::<
            LoopOptimizationReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLoopOptimizationReducer>,
            GraphEmitter<StackBottom<Self, List1ReducerBase>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLoopPeelingReducerMachineOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LoopPeelingReducerStackBottom>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::goto::<
                        LoopPeelingReducerStackBottom,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::goto::<
                        LoopPeelingReducerStackBottom,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::goto::<
            LoopPeelingReducerStackBottom,
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            GraphEmitter<StackBottom<Self, List1>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1_2>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_2>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LoopStackCheckElisionReducerReducerBase>::bind::<
            LoopStackCheckElisionReducerReducerBase,
            Self,
            List1_2,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
            Self,
            List1_2,
            Self,
            List1_2,
            LoopStackCheckElisionReducerReducerBase,
            Self,
            List1_2,
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        (),
                        LoopStackCheckElisionReducerReducerBase,
                        Self,
                        List1_2,
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                        LoopStackCheckElisionReducerReducerBase,
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1_2>>,
                        (),
                        LoopStackCheckElisionReducerReducerBase,
                        Self,
                        List1_2,
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
                        LoopStackCheckElisionReducerReducerBase,
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::goto_3::<
            LoopStackCheckElisionReducerReducerBase,
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ValueNumberingReducer>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::bind::<
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            Self,
            List1ValueNumberingReducer,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            (),
            (),
            (),
            (),
            Self,
            List1ValueNumberingReducer,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
                        LoopStackCheckElisionReducer<LoopUnrollingReducer>,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
                        LoopStackCheckElisionReducer<LoopUnrollingReducer>,
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::goto::<
            LoopStackCheckElisionReducer<LoopUnrollingReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            GraphEmitter<StackBottom<Self, List1ValueNumberingReducer>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerMachineOptimizationReducerBranchEliminationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitorBranchEliminationReducer::bind::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
            Self,
            List1,
            Self,
            List1,
            (),
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::goto_3::<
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
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerMachineOptimizationReducerMemoryOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitorMemoryOptimizationReducer::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        GraphEmitter<StackBottom<Self, List1>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            GraphEmitter<StackBottom<Self, List1>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerMachineOptimizationReducerValueNumberingReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
        >::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            Self,
            List1ReducerBase,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::goto::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::goto::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::goto::<
            MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            GraphEmitter<StackBottom<Self, List1ReducerBase>>,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerMaglevAssertTypesReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1WasmJSLoweringReducer>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1WasmJSLoweringReducer>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<MaglevAssertTypesReducer>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>,
            Self,
            List1WasmJSLoweringReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceMaglevAssertTypesReducer::catch_block_begin::<
                        UniformReducerAdapter<
                            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                        >,
                        Object,
                        Self,
                        List1WasmJSLoweringReducer,
                        List1WasmJSLoweringReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMaglevAssertTypesReducer::goto::<
                        MaglevAssertTypesReducer,
                        StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                        Self,
                        List1WasmJSLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceMaglevAssertTypesReducer::catch_block_begin::<
                        UniformReducerAdapter<
                            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                        >,
                        Object,
                        Self,
                        List1WasmJSLoweringReducer,
                        List1WasmJSLoweringReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceMaglevAssertTypesReducer::goto::<
                        MaglevAssertTypesReducer,
                        StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
                        Self,
                        List1WasmJSLoweringReducer,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceMaglevAssertTypesReducer::goto::<
            MaglevAssertTypesReducer,
            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
            Self,
            List1WasmJSLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerTypedOptimizationsReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<TypedOptimizationsReducer>::bind::<
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            Self,
            List1ReducerBase,
            Self,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceTypedOptimizationsReducer::catch_block_begin_typed_optimizations_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceTypedOptimizationsReducer::goto::<
                        TypedOptimizationsReducer,
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceTypedOptimizationsReducer::catch_block_begin_typed_optimizations_reducer(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceTypedOptimizationsReducer::goto::<
                        TypedOptimizationsReducer,
                        TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceTypedOptimizationsReducer::goto::<
            TypedOptimizationsReducer,
            TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmInJSInliningReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                WasmInJSInliningReducer,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<WasmInJSInliningReducer>::bind::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            Self,
            List1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmInJSInliningReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        Object,
                        WasmInJSInliningReducer,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceWasmInJSInliningReducer::goto::<
                        WasmInJSInliningReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmInJSInliningReducer::catch_block_begin::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        Object,
                        WasmInJSInliningReducer,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceWasmInJSInliningReducer::goto::<
                        WasmInJSInliningReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        WasmInJSInliningReducer,
                        Self,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmInJSInliningReducer::goto::<
            WasmInJSInliningReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            WasmInJSInliningReducer,
            Self,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>::bind::<
            WasmGCTypedOptimizationReducer,
            Self,
            List1ReducerBase,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::goto::<
                        WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
                        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::goto::<
                        WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
                        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::goto::<
            WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>,
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmLoweringReducerMachineOptimizationReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
        >::bind_2::<Self, List1ReducerBase, Self, List1ReducerBase>(
            rt::base_after::<AssemblerData, _, _>(this), block
        );
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::goto::<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::goto::<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::goto::<
            WasmLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
            >,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1MachineLoweringReducer>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::bind::<
            VariableReducerMachineOptimizationReducerSelectLoweringReducer,
            Self,
            List1MachineLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            Self,
            List1MachineLoweringReducer,
            Self,
            List1MachineLoweringReducer,
            Self,
            List1MachineLoweringReducer,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::goto_3::<
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        Self,
                        GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::catch_block_begin::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        Object,
                        GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::goto_3::<
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        Self,
                        GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::goto_3::<
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
            VariableReducerMachineOptimizationReducerSelectLoweringReducer,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            Self,
            GraphEmitter<StackBottom<Self, List1MachineLoweringReducer>>,
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmRevecReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<WasmRevecReducer>::bind_2::<Self, List1GraphEmitter, (), ()>(
            rt::base_after::<AssemblerData, _, _>(this),
            block,
        );
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmRevecReducer::catch_block_begin_wasm_revec_reducer(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceWasmRevecReducer::goto::<
                        WasmRevecReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmRevecReducer::catch_block_begin_wasm_revec_reducer(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceWasmRevecReducer::goto::<
                        WasmRevecReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmRevecReducer::goto::<
            WasmRevecReducer,
            EmitProjectionReducer<AssemblerOpInterfaceWasmRevecReducer>,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerWasmShuffleReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<WasmShuffleReducer>::bind_2::<Self, List1GraphEmitter, (), ()>(
            rt::base_after::<AssemblerData, _, _>(this),
            block,
        );
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceWasmShuffleReducer::catch_block_begin_3(rt::base_after::<AssemblerData, _, _>(
                        this,
                    ));
                    AssemblerOpInterfaceWasmShuffleReducer::goto::<
                        WasmShuffleReducer,
                        AssemblerOpInterfaceWasmShuffleReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceWasmShuffleReducer::catch_block_begin_3(rt::base_after::<AssemblerData, _, _>(
                        this,
                    ));
                    AssemblerOpInterfaceWasmShuffleReducer::goto::<
                        WasmShuffleReducer,
                        AssemblerOpInterfaceWasmShuffleReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceWasmShuffleReducer::goto::<
            WasmShuffleReducer,
            AssemblerOpInterfaceWasmShuffleReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerGraphVisitor {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1_3>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1_3>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>>::bind_2::<
            Self,
            List1_3,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceGraphVisitorGraphVisitor::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceGraphVisitorGraphVisitor::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
                        AssemblerOpInterfaceGraphVisitorGraphVisitor,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceGraphVisitorGraphVisitor::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(this));
                    AssemblerOpInterfaceGraphVisitorGraphVisitor::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
                        AssemblerOpInterfaceGraphVisitorGraphVisitor,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceGraphVisitorGraphVisitor::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>,
            AssemblerOpInterfaceGraphVisitorGraphVisitor,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerGraphVisitor_2 {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1GraphEmitter>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1GraphEmitter>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        GraphVisitor::<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>::bind_2::<
            Self,
            List1GraphEmitter,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, ReschedulingReducer>(this)
                as *mut GraphVisitor<EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>>,
            block,
        );
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceGraphVisitorReschedulingReducer::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceGraphVisitorReschedulingReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                        AssemblerOpInterfaceGraphVisitorReschedulingReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceGraphVisitorReschedulingReducer::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceGraphVisitorReschedulingReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
                        AssemblerOpInterfaceGraphVisitorReschedulingReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceGraphVisitorReschedulingReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorReschedulingReducer>,
            AssemblerOpInterfaceGraphVisitorReschedulingReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerDataViewLoweringReducerFastApiCallLoweringReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>::bind::<Self, List1, (), ()>(rt::base_after::<AssemblerData, _, SelectLoweringReducerGraphEmitter>(this) as *mut VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>, block);
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::catch_block_begin_3(
                        rt::base_after::<AssemblerData, _, _>(this),
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}

impl AssemblerDataViewLoweringReducerVariableReducer {
    #[inline(always)]
    pub unsafe fn bind(this: *mut Self, block: *mut Block) -> bool {
        if Block::is_loop(block) && !Block::single_loop_predecessor(block).is_null() {
            // {block} is a loop header that had multiple incoming forward edges, and
            // for which we've created a "single_predecessor" block. We bind it now,
            // and insert a single Goto to the original loop header.
            Self::bind_reachable(this, Block::single_loop_predecessor(block));
            // We need to go through a raw Emit because calling this->Goto would go
            // through AddPredecessor and split_edge, which would wrongly try to
            // prevent adding more predecessors to the loop header.
            GraphEmitter::<StackBottom<Self, List1ReducerBase>>::emit::<
                *mut Block,
                bool,
                GotoOp,
                0,
                GraphEmitter<StackBottom<Self, List1ReducerBase>>,
                { OperationT::<GotoOp>::OPCODE as u8 },
            >(rt::base_after::<AssemblerData, _, _>(this), block, /* is_backedge */ false);
        }
        if !Graph::add_with_block(Self::output_graph(this), block) {
            return false;
        }
        (*this).current_block = block;
        VariableReducer::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>::bind::<
            Self,
            List1ReducerBase,
            (),
            (),
        >(
            rt::base_after::<
                AssemblerData,
                _,
                SelectLoweringReducer<
                    DataViewLoweringReducer<
                        VariableReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        >,
                    >,
                >,
            >(this)
                as *mut VariableReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                >,
            block,
        );
        true
    }

    #[inline]
    pub unsafe fn split_edge(this: *mut Self, source: *mut Block, destination: *mut Block) {
        // Creating the new intermediate block
        let intermediate_block = Self::new_block(this);
        Block::set_kind(intermediate_block, BlockKind::BranchTarget);
        // Updating "predecessor" edge of {intermediate_block}. This needs to be
        // done before calling Bind, because otherwise Bind will think that this
        // block is not reachable.
        Block::add_predecessor(intermediate_block, source);
        // Updating {source}'s last Branch/Switch/CheckException. Note that
        // this must be done before Binding {intermediate_block}, otherwise,
        // Reducer::Bind methods will see an invalid block being bound (because its
        // predecessor would be a branch, but none of its targets would be the block
        // being bound).
        let op = Graph::get_mut(
            Self::output_graph(this),
            Graph::previous_index(Self::output_graph(this), Block::end(source)),
        );
        match (*op).opcode {
            Opcode::Branch => {
                let branch = Operation::cast_mut::<BranchOp>(op);
                if (*branch).if_true == destination {
                    (*branch).if_true = intermediate_block;
                    // We enforce that Branches if_false and if_true can never be the same
                    // (there is a DCHECK in Assembler::Branch enforcing that).
                } else {
                    (*branch).if_false = intermediate_block;
                }
            }
            Opcode::CheckException => {
                let catch_exception_op = Operation::cast_mut::<CheckExceptionOp>(op);
                if (*catch_exception_op).didnt_throw_block == destination {
                    (*catch_exception_op).didnt_throw_block = intermediate_block;
                    // We assume that CheckException's successor and catch_block
                    // can never be the same (there is a DCHECK in
                    // CheckExceptionOp::Validate enforcing that).
                } else if (*catch_exception_op).catch_block == destination {
                    (*catch_exception_op).catch_block = intermediate_block;
                    // A catch block always has to start with a `CatchBlockBeginOp`.
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                } else {
                    let handler = find_if(
                        (*catch_exception_op).effect_handlers.begin(),
                        (*catch_exception_op).effect_handlers.end(),
                        move |handler: *const EffectHandler| (*handler).block == destination,
                    );
                    (*handler).block = intermediate_block;
                    Self::bind_reachable(this, intermediate_block);
                    Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
                    // An effect handler block always has to start with a
                    // `CatchBlockBeginOp`.
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::catch_block_begin_3(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        this
                    ));
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(this), destination);
                    return;
                }
            }
            Opcode::Switch => {
                let switch_op = Operation::cast_mut::<SwitchOp>(op);
                let mut found = false;
                for case_block in rt::each((*switch_op).cases.begin(), (*switch_op).cases.end()) {
                    if (*case_block).destination == destination {
                        (*case_block).destination = intermediate_block;
                        found = true;
                        break;
                    }
                }
                if !found {
                    (*switch_op).default_case = intermediate_block;
                }
            }
            _ => {
                unreachable!();
            }
        }
        Self::bind_reachable(this, intermediate_block);
        Block::set_origin(intermediate_block, Block::origin_for_block_end(source));
        // Inserting a Goto in {intermediate_block} to {destination}. This will
        // create the edge from {intermediate_block} to {destination}. Note that
        // this will call AddPredecessor, but we've already removed the possible
        // edge of {destination} that need splitting, so no risks of infinite
        // recursion here.
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::goto::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(this), destination);
    }
}
