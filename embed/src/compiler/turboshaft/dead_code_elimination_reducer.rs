// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/dead_code_elimination_reducer.rs, or alone.

use super::*;

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> {
    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerMaglevAssertTypesReducer,
            List1WasmJSLoweringReducer,
            MaglevAssertTypesReducer,
        >(this, ig_index.base)
        {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_goto(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, gto))
    }
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> {
    #[inline]
    pub unsafe fn reduce_input_graph_goto(this: *mut Self, ig_index: V<None_>, gto: *const GotoOp) -> V<None_> {
        if Self::try_rewrite_branch::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
        >(this, ig_index.base)
        {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_goto(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            gto,
        ))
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
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for DeadCodeEliminationReducer<Next>
where
    Continuation: ReduceInputGraph<Op, T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_2, T2_3> + New<Next>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex {
        DeadCodeEliminationReducer::<Next>::reduce_input_graph_operation::<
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
        >(this, ig_index, op)
    }
}
