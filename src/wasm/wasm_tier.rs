// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-tier.h

use crate::src::base::logging::V8_Fatal;

/// All the tiers of Wasm execution.
pub type ExecutionTier = i8;
pub mod execution_tier {
    pub const kNone: i8 = 0;
    pub const kLiftoff: i8 = 1;
    pub const kTurbofan: i8 = 2;
}

#[inline]
pub unsafe fn ExecutionTierToString(tier: ExecutionTier) -> *const i8 {
    match tier {
        execution_tier::kTurbofan => return c"turbofan".as_ptr(),
        execution_tier::kLiftoff => return c"liftoff".as_ptr(),
        execution_tier::kNone => return c"none".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// {kForDebugging} is used for default tiered-down code, {kWithBreakpoints} if
/// the code also contains breakpoints, and {kForStepping} for code that is
/// flooded with breakpoints.
pub type ForDebugging = i8;
pub const kNotForDebugging: ForDebugging = 0;
pub const kForDebugging: ForDebugging = 1;
pub const kWithBreakpoints: ForDebugging = 2;
pub const kForStepping: ForDebugging = 3;

pub type DebugState = bool;
pub const kNotDebugging: DebugState = false;
pub const kDebugging: DebugState = true;
