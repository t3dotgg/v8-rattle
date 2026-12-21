// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer-version.h

use rt::{Place as _, Ptr, Text as _};

// Compile-time constants.
//
// This header provides access to information about the value serializer at
// compile time, without declaring or defining any symbols that require linking
// to V8.

#[inline]
pub unsafe fn current_value_serializer_format_version() -> u32 { 16 }
