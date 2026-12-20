// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.h

use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::turboshaft::graph::{Graph, OperationBuffer_ReplaceScope};
use crate::src::compiler::turboshaft::index::{OpIndex, ShadowyOpIndexVectorWrapper};
use crate::src::compiler::turboshaft::operations::{Operation, OperationT, PhiOp};
use crate::src::compiler::turboshaft::representations::WordRepresentation;

impl Graph {
    #[inline]
    pub unsafe fn Replace_PhiOp_0248(
        this: *mut Self,
        replaced: OpIndex,
        args: base_Vector_d161b<OpIndex>,
        args_3: WordRepresentation,
    ) {
        let old_op = Self::Get(this, replaced) as *const Operation;
        Self::DecrementInputUses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let new_op: *mut PhiOp = {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            OperationT::<PhiOp>::New_WordRepresentation(
                this,
                ShadowyOpIndexVectorWrapper::new_Vector_const_OpIndex(args),
                args_3,
            )
        };
        (*new_op).base.base.saturated_use_count = old_uses;
        Self::IncrementInputUses_PhiOp(this, new_op);
    }
}
