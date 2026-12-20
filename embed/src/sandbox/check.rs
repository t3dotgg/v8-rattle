// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/check.h
// What libv8.so has in another form than src/sandbox/check.rs, or alone.

use super::*;

macro_rules! sbxcheck_ge {
    ($lhs:expr, $rhs:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_i32($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
    ($lhs:expr, $rhs:expr) => {
        let _cmp = crate::src::copies::base::logging::cmp_ge_impl_u32_2::<u32>($lhs, $rhs);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, c"length >= 2");
    };
}
pub(crate) use sbxcheck_ge;
