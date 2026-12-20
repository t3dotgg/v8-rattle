// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.cc, src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_gc_typed_optimization_reducer.rs, or alone.

use super::*;

rt::forward!(WasmGCTypedOptimizationReducer as Bind<(), (), (), (), (), (), (), (), (), (), (), (), ()>: bind(this: *mut Self, new_block: *mut Block) = Self::bind);
