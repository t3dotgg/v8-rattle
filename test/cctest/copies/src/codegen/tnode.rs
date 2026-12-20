// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_ReadOnly_Undefined, TNode_Symbol, TNode_Union_JSFunction_Undefined, TNode_Union_JSReceiver_Undefined,
};
use crate::src::codegen::tnode::TNode_Object;

impl TNode_Object {
    #[inline]
    pub unsafe fn new_Symbol(other: TNode_Symbol) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }
}

impl TNode_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn new_ReadOnly_Undefined(other: TNode_ReadOnly_Undefined) -> Self { Self { node_: other.node_ } }
}
