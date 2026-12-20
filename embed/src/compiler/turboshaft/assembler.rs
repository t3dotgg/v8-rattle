// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assembler.cc, src/compiler/turboshaft/assembler.h
// What libv8.so has in another form than src/compiler/turboshaft/assembler.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};
use crate::lib::tuple::{TupleBoolMoveFloat64, __tuple_leaf};

impl<const LOOP: bool, Ts0: Copy> LabelBase<LOOP, Ts0> {
    #[inline]
    pub unsafe fn bind_2<A: Copy, T: Copy>(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> TupleBoolV<V<Ts0>>
    where
        A: Bind + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<(), (), ()>,
        V<Ts0>: HasRep,
    {
        if !<A as Bind>::bind(assembler, (*this).data.block) {
            return tuple_cat_tuple_tuple::<
                _,
                _,
                *mut TupleBool,
                _,
                tuple_2<*mut bool, *mut V<Ts0>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Ts0>>>,
                V<Ts0>,
                bool,
                __integer_sequence_0,
                *mut bool,
            >(&mut TupleBool::new(false), &mut TupleV::<V<Ts0>>::new());
        }
        tuple_cat_tuple_tuple::<
            _,
            _,
            *mut TupleBool,
            _,
            tuple_2<*mut bool, *mut V<Ts0>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Ts0>>>,
            V<Ts0>,
            bool,
            __integer_sequence_0,
            *mut bool,
        >(&mut TupleBool::new(true), &mut Self::materialize_phis::<A, T>(this, assembler))
    }
}

impl LabelBase<false, Float64> {
    #[inline]
    pub unsafe fn bind<A: Copy, T: Copy>(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> TupleBoolV<V<Float64>>
    where
        A: Bind + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<(), (), ()>,
    {
        if !<A as Bind>::bind(assembler, (*this).data.block) {
            return tuple_cat_tuple_tuple::<
                _,
                _,
                *mut TupleBool,
                _,
                TupleBoolMoveFloat64,
                V<Float64>,
                bool,
                __integer_sequence_0,
                *mut bool,
            >(&mut TupleBool::new(false), &mut TupleV::<V<Float64>>::new());
        }
        tuple_cat_tuple_tuple::<
            _,
            _,
            *mut TupleBool,
            _,
            TupleBoolMoveFloat64,
            V<Float64>,
            bool,
            __integer_sequence_0,
            *mut bool,
        >(&mut TupleBool::new(true), &mut Self::materialize_phis_2::<_, T>(this, assembler))
    }
}

impl<const LOOP: bool, const N: usize> LabelBase<LOOP, WordWithBits<N>> {
    #[inline]
    pub unsafe fn bind<A: Copy, T: Copy>(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> TupleBoolV<V<WordWithBits<N>>>
    where
        A: Bind + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: Phi<(), (), ()>,
        V<WordWithBits<N>>: HasRep_2,
    {
        if !<A as Bind>::bind(assembler, (*this).data.block) {
            return tuple_cat_tuple_tuple::<
                _,
                _,
                *mut TupleBool,
                _,
                tuple_2<
                    *mut bool,
                    *mut V<WordWithBits<N>>,
                    __tuple_leaf<0, *mut bool>,
                    __tuple_leaf<1, *mut V<WordWithBits<N>>>,
                >,
                V<WordWithBits<N>>,
                bool,
                __integer_sequence_0,
                *mut bool,
            >(&mut TupleBool::new(false), &mut TupleV::<V<WordWithBits<N>>>::new());
        }
        tuple_cat_tuple_tuple::<
            _,
            _,
            *mut TupleBool,
            _,
            tuple_2<
                *mut bool,
                *mut V<WordWithBits<N>>,
                __tuple_leaf<0, *mut bool>,
                __tuple_leaf<1, *mut V<WordWithBits<N>>>,
            >,
            V<WordWithBits<N>>,
            bool,
            __integer_sequence_0,
            *mut bool,
        >(&mut TupleBool::new(true), &mut Self::materialize_phis_2::<A, T>(this, assembler))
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
    pub unsafe fn bind_loop<A: Copy, T: Copy>(
        this: *mut Self,
        assembler: *mut A,
        bind_location: SourceLocation,
    ) -> TupleBoolV<V<Ts0>>
    where
        A: Bind,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<A, T>>>>: PendingLoopPhi<Ts0, (), (), (), ()>,
    {
        if !<A as Bind>::bind(assembler, (*this).loop_header_data.block) {
            return tuple_cat_tuple_tuple::<
                _,
                _,
                *mut TupleBool,
                _,
                tuple_2<*mut bool, *mut V<Ts0>, __tuple_leaf<0, *mut bool>, __tuple_leaf<1, *mut V<Ts0>>>,
                V<Ts0>,
                bool,
                __integer_sequence_0,
                *mut bool,
            >(&mut TupleBool::new(false), &mut TupleV::<V<Ts0>>::new());
        }
        let mut pending_loop_phis = Self::materialize_loop_phis::<A, T>(assembler, &raw mut (*this).loop_header_data);
        optional_2::<TupleV<V<Ts0>>, OptionalMoveBaseTrue<TupleV<V<Ts0>>, __optional_copy_base<TupleV<V<Ts0>>>>>::assign_value(&raw mut (*this).pending_loop_phis, &raw mut pending_loop_phis);
        tuple_cat_bool(&mut TupleBool::new(true), &raw mut pending_loop_phis)
    }
}

impl<T: Copy, U: Copy> AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> {
    #[inline]
    pub unsafe fn control_flow_helper_while(
        ret: *mut TupleBoolLoopLabel,
        this: *mut Self,
        cond_builder: *mut function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>,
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
        Self::control_flow_helper_goto_loop_label_ref::<_, _, _, tuple_0, tuple_0, tuple_0, (), (), ()>(
            this,
            loop_header,
            rt::zeroed!(tuple_0),
        );
        let bound = LoopLabel_2::bind_loop(loop_header, Self::asm(this), SourceLocation::current_if_debug()).parts().0;
        let cond = function_2::call::<V<Word32>>(cond_builder);
        Self::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(
            this,
            ConditionWithHint::new(cond, BranchHint::None),
            loop_exit,
            rt::zeroed!(tuple_0),
        );
        make_tuple_label(ret, bound, loop_header, loop_exit);
    }
}
