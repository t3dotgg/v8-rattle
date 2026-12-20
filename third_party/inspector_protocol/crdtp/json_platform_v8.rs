// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_platform_v8.cc

use crate::lib::array::array;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::src::base::vector::Vector;
use crate::src::numbers::conversions::{ConversionFlag, double_to_string_view, string_to_double};

// These routines are implemented in json_platform.cc, or in a
// platform-dependent (code-base dependent) custom replacement.
// E.g., json_platform_chromium.cc, json_platform_v8.cc.

// This file is V8 specific. It's not rolled from the upstream project.

/// Parses |str| into |result|. Returns false iff there are
/// leftover characters or parsing errors.
pub unsafe fn str_to_d(str_: *const i8, result: *mut f64) -> bool {
    *result = string_to_double(str_, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
    isfinite_f64(*result)
}

/// Prints |value| in a format suitable for JSON.
pub unsafe fn d_to_str(ret: *mut basic_string<i8>, value: f64) {
    rt::local!(buffer, array<i8, 100>);
    <basic_string<i8>>::construct_with_t(
        ret,
        double_to_string_view(value, Vector::<i8>::from_array::<100>(buffer)),
        rt::zeroed!(allocator<i8>),
    );
}
