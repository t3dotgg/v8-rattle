// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/abort-mode.cc, src/base/abort-mode.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// This file describes the way aborts are handled in OS::Abort and the way
// DCHECKs are working.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbortMode {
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
    ExitWithSuccessAndIgnoreDcheckFailures,
    ExitWithFailureAndIgnoreDcheckFailures,
    /// Used in combination with automated vulnerability discovery systems to
    /// ignore fatal errors that do not have any security impact.
    /// For everything else the default behavior is used.
    ExitIfNoSecurityImpact,
    /// DCHECKs, CHECKs, etc. use IMMEDIATE_CRASH() to signal abnormal program
    /// termination. See the --hard-abort flag for more details.
    ImmediateCrash,
    /// CHECKs, DCHECKs, etc. use abort() to signal abnormal program termination.
    Default,
}

#[inline(always)]
pub unsafe fn controlled_crashes_are_harmless() -> bool {
    matches!(*G_ABORT_MODE.p(), AbortMode::ExitWithSuccessAndIgnoreDcheckFailures)
        || matches!(*G_ABORT_MODE.p(), AbortMode::ExitWithFailureAndIgnoreDcheckFailures)
}

#[inline(always)]
pub unsafe fn dcheck_failures_are_ignored() -> bool {
    matches!(*G_ABORT_MODE.p(), AbortMode::ExitWithSuccessAndIgnoreDcheckFailures)
        || matches!(*G_ABORT_MODE.p(), AbortMode::ExitWithFailureAndIgnoreDcheckFailures)
}

#[inline(always)]
pub unsafe fn fatal_errors_with_no_security_impact_should_exit() -> bool {
    matches!(*G_ABORT_MODE.p(), AbortMode::ExitIfNoSecurityImpact)
}

pub static G_ABORT_MODE: rt::Global<AbortMode> = rt::Global::new(AbortMode::Default);
