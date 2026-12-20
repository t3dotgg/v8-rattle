// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-checker.h

/// Maps for strings allocated as the first maps in r/o space, so their lower
/// bound is zero.
pub const kStringMapLowerBound: u32 = 0;

/// If we have a receiver and need to distinguish whether it is a string or not,
/// it suffices to check whether it is less-than-equal to the following value.
pub const kStringMapUpperBound: u32 = crate::static_roots::ThinOneByteStringMap;
