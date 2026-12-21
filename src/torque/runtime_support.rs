// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/runtime-support.h

use rt::{Place as _, Ptr, Text as _};

/// Utility for extracting the underlying type of an enum, returns the type
/// itself if not an enum.
pub unsafe fn cast_to_underlying_type_if_enum<T: Copy>(x: T) -> T { x }
