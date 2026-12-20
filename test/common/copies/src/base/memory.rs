// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::src::base::memory::ReadUnalignedValue_i32;

#[inline]
pub unsafe fn ReadLittleEndianValue_i32(p: usize) -> i32 { ReadUnalignedValue_i32(p) }
