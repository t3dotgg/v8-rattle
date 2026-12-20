// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/abort-mode.cc, src/base/abort-mode.h

pub static g_abort_mode: rt::Global<AbortMode> = rt::Global::new(abort_mode::kDefault);

// This file describes the way aborts are handled in OS::Abort and the way
// DCHECKs are working.

pub type AbortMode = i32;
pub mod abort_mode {
    /// Used for example for fuzzing when controlled crashes are harmless, such
    /// as for example for the sandbox. With this:
    ///  - DCHECKs are turned into No-ops and as such V8 is allowed to continue
    ///    execution. This way, the fuzzer can progress past them.
    ///  - CHECKs, FATAL, etc. are turned into regular exits, which allows fuzzers
    ///    to ignore them, as they are harmless in this context.
    ///  - The exit code will either be zero (signaling success) or non-zero
    ///    (signaling failure). The former is for example used in tests in which a
    ///    controlled crash counts as success (for example in sandbox regression
    ///    tests), the latter is typically used for fuzzing where samples that exit
    ///    in this way should be discarded and not mutated further.
    pub const kExitWithSuccessAndIgnoreDcheckFailures: i32 = 0;
    pub const kExitWithFailureAndIgnoreDcheckFailures: i32 = 1;
    /// Used in combination with automated vulnerability discovery systems to
    /// ignore fatal errors that do not have any security impact.
    /// For everything else the default behavior is used.
    pub const kExitIfNoSecurityImpact: i32 = 2;
    /// DCHECKs, CHECKs, etc. use IMMEDIATE_CRASH() to signal abnormal program
    /// termination. See the --hard-abort flag for more details.
    pub const kImmediateCrash: i32 = 3;
    /// CHECKs, DCHECKs, etc. use abort() to signal abnormal program termination.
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
