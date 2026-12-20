// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc
// What libv8.so has in another form than test/unittests/compiler/turboshaft/turboshaft_typer_unittest.rs, or alone.

use super::*;
use crate::src::base::growing_circular_queue::Allocate;

impl<T: Copy> Slices<T> {
    #[inline]
    pub unsafe fn new(slices: initializer_list<T>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        allocator<T>: Allocate<T>,
    {
        Self { slices: vector::<T, allocator<T>>::from_initializer_list(slices) }
    }
}
