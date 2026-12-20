// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phase.h

use crate::src::base::logging::V8_Fatal;

/// WARNING: Phases in this list should be sorted by when they appear in the
/// pipeline. This is then used by the printer/verifier to print/verify
/// invariants that only hold (or don't hold) after some specific phases. For
/// instance, after the AnyUseMarking phase, nodes have regalloc data that the
/// printer can print.
pub type MaglevPhase = u32;
pub const kNone: MaglevPhase = 0;
pub const kMaglevGraphBuilding: MaglevPhase = 1;
pub const kInlining: MaglevPhase = 2;
pub const kLoopPeeling: MaglevPhase = 3;
pub const kTruncationPropagation: MaglevPhase = 4;
pub const kTruncation: MaglevPhase = 5;
pub const kPostOptimizer: MaglevPhase = 6;
pub const kPrePhiUntagging: MaglevPhase = 7;
pub const kPhiUntagging: MaglevPhase = 8;
pub const kEscapeAnalysis: MaglevPhase = 9;
pub const kRangeAnalysis: MaglevPhase = 10;
pub const kAnyUseMarking: MaglevPhase = 11;
pub const kDeadNodeSweeping: MaglevPhase = 12;
pub const kDuringRegAlloc: MaglevPhase = 13;
pub const kRegAlloc: MaglevPhase = 14;
pub const kCodeGen: MaglevPhase = 15;

#[inline]
pub unsafe fn PhaseName(phase: MaglevPhase) -> *const i8 {
    match phase {
        kNone => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        kMaglevGraphBuilding => return c"Maglev graph building".as_ptr(),
        kInlining => return c"Non-eager inlining".as_ptr(),
        kLoopPeeling => return c"Non-eager loop peeling".as_ptr(),
        kTruncationPropagation => return c"Truncation propagation".as_ptr(),
        kTruncation => return c"Truncation".as_ptr(),
        kPostOptimizer => return c"Post optimizer".as_ptr(),
        kPrePhiUntagging => return c"Pre phi untagging".as_ptr(),
        kPhiUntagging => return c"Phi untagging".as_ptr(),
        kEscapeAnalysis => return c"Escape analysis".as_ptr(),
        kRangeAnalysis => return c"Range analysis".as_ptr(),
        kAnyUseMarking => return c"AnyUseMarking".as_ptr(),
        kDeadNodeSweeping => return c"Dead nodes sweeping".as_ptr(),
        kDuringRegAlloc => return c"During register allocation".as_ptr(),
        kRegAlloc => return c"Register allocation".as_ptr(),
        kCodeGen => return c"Code generation".as_ptr(),
        _ => {}
    }
    rt::unreachable()
}
