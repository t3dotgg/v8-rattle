// Copyright 2019 The V8 Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_platform_v8.cc

use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::base::vector::base_Vector_02473;
use crate::src::numbers::conversions::{DoubleToStringView, NO_CONVERSION_FLAG, StringToDouble};

// These routines are implemented in json_platform.cc, or in a
// platform-dependent (code-base dependent) custom replacement.
// E.g., json_platform_chromium.cc, json_platform_v8.cc.

// This file is V8 specific. It's not rolled from the upstream project.

/// Parses |str| into |result|. Returns false iff there are
/// leftover characters or parsing errors.
pub unsafe fn StrToD(str_: *const i8, result: *mut f64) -> bool {
    *result = StringToDouble(str_, NO_CONVERSION_FLAG, 0.0);
    isfinite_f64(*result)
}

/// Prints |value| in a format suitable for JSON.
pub unsafe fn DToStr(ret: *mut basic_string<i8>, value: f64) {
    rt::local!(buffer, __Cr_array_b7f31<i8, 100>);
    <basic_string<i8>>::ctor_string_view_0(
        ret,
        DoubleToStringView(value, base_Vector_02473::<i8>::new_T_64::<100>(buffer)),
        rt::zeroed!(allocator<i8>),
    );
}
