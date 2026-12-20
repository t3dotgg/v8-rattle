// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/pending-allocations.cc, src/heap/pending-allocations.h
// What libv8.so has in another form than src/heap/pending_allocations.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithHeap_2;

rt::forward!(YoungPendingAllocations as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
