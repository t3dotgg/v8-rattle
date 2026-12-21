// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phase.h

use crate::src::base::logging::unreachable;
use rt::{Place as _, Ptr, Text as _};

/// WARNING: Phases in this list should be sorted by when they appear in the
/// pipeline. This is then used by the printer/verifier to print/verify
/// invariants that only hold (or don't hold) after some specific phases. For
/// instance, after the AnyUseMarking phase, nodes have regalloc data that the
/// printer can print.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaglevPhase {
    None,
    MaglevGraphBuilding,
    Inlining,
    LoopPeeling,
    TruncationPropagation,
    Truncation,
    PostOptimizer,
    PrePhiUntagging,
    PhiUntagging,
    EscapeAnalysis,
    BranchThreading,
    RangeAnalysis,
    AnyUseMarking,
    DeadNodeSweeping,
    DuringRegAlloc,
    RegAlloc,
    CodeGen,
}

#[inline]
pub unsafe fn phase_name(phase: MaglevPhase) -> Ptr<i8> {
    match phase {
        MaglevPhase::None => unreachable!(),
        MaglevPhase::MaglevGraphBuilding => c"Maglev graph building".p(),
        MaglevPhase::Inlining => c"Non-eager inlining".p(),
        MaglevPhase::LoopPeeling => c"Non-eager loop peeling".p(),
        MaglevPhase::TruncationPropagation => c"Truncation propagation".p(),
        MaglevPhase::Truncation => c"Truncation".p(),
        MaglevPhase::PostOptimizer => c"Post optimizer".p(),
        MaglevPhase::PrePhiUntagging => c"Pre phi untagging".p(),
        MaglevPhase::PhiUntagging => c"Phi untagging".p(),
        MaglevPhase::EscapeAnalysis => c"Escape analysis".p(),
        MaglevPhase::BranchThreading => c"Branch threading".p(),
        MaglevPhase::RangeAnalysis => c"Range analysis".p(),
        MaglevPhase::AnyUseMarking => c"AnyUseMarking".p(),
        MaglevPhase::DeadNodeSweeping => c"Dead nodes sweeping".p(),
        MaglevPhase::DuringRegAlloc => c"During register allocation".p(),
        MaglevPhase::RegAlloc => c"Register allocation".p(),
        MaglevPhase::CodeGen => c"Code generation".p(),
    }
}
