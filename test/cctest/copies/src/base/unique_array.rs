// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::include::v8_profiler::LineTick;
use crate::src::base::unique_array::UniqueArray;

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
impl rt::Destroy for UniqueArray<LineTick> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<LineTick>) { <UniqueArray<LineTick>>::destroy(this) }
}
