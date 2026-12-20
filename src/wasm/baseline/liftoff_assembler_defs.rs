// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-assembler-defs.h

use crate::src::codegen::x64::register_x64::{Register, r12};

/// For the "WasmLiftoffFrameSetup" builtin.
pub const kLiftoffFrameSetupFunctionReg: Register = r12;
