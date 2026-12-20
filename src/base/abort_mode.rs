// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/abort-mode.cc, src/base/abort-mode.h

pub static g_abort_mode: rt::Global<AbortMode> = rt::Global::new(abort_mode::kDefault);

pub type AbortMode = i32;
pub mod abort_mode {
    pub const kExitWithSuccessAndIgnoreDcheckFailures: i32 = 0;
    pub const kExitWithFailureAndIgnoreDcheckFailures: i32 = 1;
    pub const kExitIfNoSecurityImpact: i32 = 2;
    pub const kImmediateCrash: i32 = 3;
    pub const kDefault: i32 = 4;
}

#[inline(always)]
pub unsafe fn ControlledCrashesAreHarmless() -> bool {
    *g_abort_mode.p() == abort_mode::kExitWithSuccessAndIgnoreDcheckFailures
        || *g_abort_mode.p() == abort_mode::kExitWithFailureAndIgnoreDcheckFailures
}

#[inline(always)]
pub unsafe fn DcheckFailuresAreIgnored() -> bool {
    *g_abort_mode.p() == abort_mode::kExitWithSuccessAndIgnoreDcheckFailures
        || *g_abort_mode.p() == abort_mode::kExitWithFailureAndIgnoreDcheckFailures
}

#[inline(always)]
pub unsafe fn FatalErrorsWithNoSecurityImpactShouldExit() -> bool {
    *g_abort_mode.p() == abort_mode::kExitIfNoSecurityImpact
}
