// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/assert_types_reducer.rs, or alone.

use super::*;

impl<Op: Copy, Continuation: Copy, const N: u8, T: Copy>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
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
    > for AssertTypesReducer
where
    Continuation: ReduceInputGraph<Op, T, (), (), (), (), (), (), (), (), (), (), ()>
        + New<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>,
    Op: OutputsRep,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        AssertTypesReducer::reduce_input_graph_operation_2::<Op, Continuation, N, T>(this, ig_index, operation)
    }
}
