// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-collections-gen.cc, src/builtins/builtins-collections-gen.h
// What libv8.so has in another form than src/builtins/builtins_collections_gen.rs, or alone.

use super::*;
use crate::test_::cctest::test_api;

rt::forward!(BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure as test_api::Call<TNode<Object>, 0, (), ()>: call(this: *const Self) -> TNode<Object> = Self::call);
