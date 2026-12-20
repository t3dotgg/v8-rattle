// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-builder.cc, src/maglev/maglev-graph-builder.h
// What libv8.so has in another form than src/maglev/maglev_graph_builder.rs, or alone.

use super::*;
use crate::test_::cctest::test_api;

rt::forward!(VisitJumpLoopClosure as test_api::Call<*mut BasicBlock, 0, (), ()>: call(this: *const Self) -> *mut BasicBlock = Self::call);
