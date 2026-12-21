// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-tier.h

use rt::{Place as _, Ptr, Text as _};

/// All the tiers of Wasm execution.
#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExecutionTier {
    None,
    Liftoff,
    Turbofan,
}

impl ExecutionTier {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i8) -> Self {
        if number < Self::None as i8 || number > Self::Turbofan as i8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn execution_tier_to_string(tier: ExecutionTier) -> Ptr<i8> {
    match tier {
        ExecutionTier::Turbofan => c"turbofan".p(),
        ExecutionTier::Liftoff => c"liftoff".p(),
        ExecutionTier::None => c"none".p(),
    }
}

/// {ForDebugging} is used for default tiered-down code, {WithBreakpoints} if
/// the code also contains breakpoints, and {ForStepping} for code that is
/// flooded with breakpoints.
#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForDebugging {
    NotForDebugging = 0,
    ForDebugging,
    WithBreakpoints,
    ForStepping,
}

impl ForDebugging {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i8) -> Self {
        if number < Self::NotForDebugging as i8 || number > Self::ForStepping as i8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugState {
    NotDebugging = 0,
    Debugging = 1,
}
