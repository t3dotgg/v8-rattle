// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/clobber-registers.cc

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn clobber_double_registers(x1: f64, x2: f64, x3: f64, x4: f64) -> f64 {
    rt::clobber_floats();
    0.0
}
