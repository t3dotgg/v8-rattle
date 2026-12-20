// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::src::codegen::tnode::{TNode_Object, TNode_WordT};

#[inline(always)]
pub unsafe fn bit_cast_i32_i32(source: *const i32) -> i32 {
    crate::src::builtins::copies::lib::__bit::bit_cast::bit_cast_i32_i32(source)
}

// implicit_cast<A>(x) triggers an implicit cast from {x} to type {A}. This is
// useful in situations where static_cast<A>(x) would do too much.
// Only use this for cheap-to-copy types, or use move semantics explicitly.
#[inline(always)]
pub unsafe fn implicit_cast_TNode_Object(x: TNode_Object) -> TNode_Object { x }

#[inline(always)]
pub unsafe fn implicit_cast_TNode_WordT(x: TNode_WordT) -> TNode_WordT { x }
