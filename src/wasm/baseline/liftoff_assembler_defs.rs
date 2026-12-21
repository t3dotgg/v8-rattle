// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-assembler-defs.h

use crate::src::codegen::x64::register_x64::{R12, Register};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// For the "WasmLiftoffFrameSetup" builtin.
pub const LIFTOFF_FRAME_SETUP_FUNCTION_REG: Register = R12;
