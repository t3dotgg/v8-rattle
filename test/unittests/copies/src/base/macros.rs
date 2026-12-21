// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use rt::{Place as _, Ptr, Text as _};

/// Bounds checks for float to integer conversions, which does truncation. Hence,
/// the range of legal values is (min - 1, max + 1).
pub unsafe fn is_inbounds_i32_f64(v: f64) -> bool {
    let lower_bound: f64 = -2147483649.0;
    let upper_bound: f64 = 2147483648.0;
    let lower_bound_is_min = false;
    let upper_bound_is_max = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if lower_bound_is_min { lower_bound <= v } else { lower_bound < v })
        && if upper_bound_is_max { v <= upper_bound } else { v < upper_bound }
}

pub unsafe fn is_inbounds_i32_f32(v: f32) -> bool {
    let lower_bound: f32 = -2.1474836e09;
    let upper_bound: f32 = 2.1474836e09;
    let lower_bound_is_min = true;
    let upper_bound_is_max = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if lower_bound_is_min { lower_bound <= v } else { lower_bound < v })
        && if upper_bound_is_max { v <= upper_bound } else { v < upper_bound }
}

pub unsafe fn is_inbounds_u32_f64(v: f64) -> bool {
    let lower_bound: f64 = -1.0;
    let upper_bound: f64 = 4294967296.0;
    let lower_bound_is_min = false;
    let upper_bound_is_max = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if lower_bound_is_min { lower_bound <= v } else { lower_bound < v })
        && if upper_bound_is_max { v <= upper_bound } else { v < upper_bound }
}

pub unsafe fn is_inbounds_u32_f32(v: f32) -> bool {
    let lower_bound: f32 = -1.0;
    let upper_bound: f32 = 4.2949673e09;
    let lower_bound_is_min = false;
    let upper_bound_is_max = false;
    // Using USE(var) is only a workaround for a GCC 8.1 bug.
    (if lower_bound_is_min { lower_bound <= v } else { lower_bound < v })
        && if upper_bound_is_max { v <= upper_bound } else { v < upper_bound }
}
