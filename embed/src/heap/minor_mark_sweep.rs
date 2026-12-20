// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-mark-sweep-inl.h, src/heap/minor-mark-sweep.cc, src/heap/minor-mark-sweep.h
// What libv8.so has in another form than src/heap/minor_mark_sweep.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithHeap_2;

rt::forward!(YoungGenerationRememberedSetsMarkingWorklist as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
