// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

/// Bounds checks for float to integer conversions, which does truncation. Hence,
/// the range of legal values is (min - 1, max + 1).
pub unsafe fn is_inbounds_i32_f64_isize(v: f64) -> bool {
    let kLowerBound: f64 = -2147483649.0;
    let kUpperBound: f64 = 2147483648.0;
    let kLowerBoundIsMin = false;
    let kUpperBoundIsMax = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_i32_f32_isize(v: f32) -> bool {
    let kLowerBound: f32 = -2.1474836e09;
    let kUpperBound: f32 = 2.1474836e09;
    let kLowerBoundIsMin = true;
    let kUpperBoundIsMax = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_u32_f64_isize(v: f64) -> bool {
    let kLowerBound: f64 = -1.0;
    let kUpperBound: f64 = 4294967296.0;
    let kLowerBoundIsMin = false;
    let kUpperBoundIsMax = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}

pub unsafe fn is_inbounds_u32_f32_isize(v: f32) -> bool {
    let kLowerBound: f32 = -1.0;
    let kUpperBound: f32 = 4.2949673e09;
    let kLowerBoundIsMin = false;
    let kUpperBoundIsMax = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if kLowerBoundIsMin { kLowerBound <= v } else { kLowerBound < v })
        && if kUpperBoundIsMax { v <= kUpperBound } else { v < kUpperBound }
}
