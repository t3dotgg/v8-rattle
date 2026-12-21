// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/constants-x64.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// The actual value of the ROOT_REGISTER is offset from the IsolateData's start
/// to take advantage of negative displacement values.
/// On x64, the smallest operand encoding allows int8 offsets, thus we select the
/// bias s.t. the first 32 8-byte slots of IsolateData are can be encoded this
/// way.
pub const ROOT_REGISTER_BIAS: i32 = 128;

/// The maximum size of the code range s.t. pc-relative calls are possible
/// between all Code objects in the range.
pub const MAX_PC_RELATIVE_CODE_RANGE_IN_MB: usize = 2048;
