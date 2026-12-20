// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/young-generation-marking-visitor-inl.h, src/heap/young-generation-marking-visitor.h
// What libv8.so has in another form than src/heap/young_generation_marking_visitor.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithHeap_2;

rt::forward!(YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }> as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::construct_from_parallel);
