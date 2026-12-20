// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/runtime-support.h

/// Utility for extracting the underlying type of an enum, returns the type
/// itself if not an enum.
pub unsafe fn CastToUnderlyingTypeIfEnum<T: Copy>(x: T) -> T { x }
