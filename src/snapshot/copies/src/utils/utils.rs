// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/utils.h

use crate::src::utils::utils::is_uintn;

#[inline]
pub unsafe fn is_uint12(x: u32) -> bool { is_uintn(x as isize, 12) }
