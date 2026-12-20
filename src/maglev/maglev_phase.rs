// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phase.h

use crate::src::base::logging::unreachable;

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
    RangeAnalysis,
    AnyUseMarking,
    DeadNodeSweeping,
    DuringRegAlloc,
    RegAlloc,
    CodeGen,
}

impl MaglevPhase {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn maglev_phase(number: u32) -> Self {
        if !matches!(number, 0..=15) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn phase_name(phase: MaglevPhase) -> *const i8 {
    match phase {
        MaglevPhase::None => unreachable!(),
        MaglevPhase::MaglevGraphBuilding => c"Maglev graph building".as_ptr(),
        MaglevPhase::Inlining => c"Non-eager inlining".as_ptr(),
        MaglevPhase::LoopPeeling => c"Non-eager loop peeling".as_ptr(),
        MaglevPhase::TruncationPropagation => c"Truncation propagation".as_ptr(),
        MaglevPhase::Truncation => c"Truncation".as_ptr(),
        MaglevPhase::PostOptimizer => c"Post optimizer".as_ptr(),
        MaglevPhase::PrePhiUntagging => c"Pre phi untagging".as_ptr(),
        MaglevPhase::PhiUntagging => c"Phi untagging".as_ptr(),
        MaglevPhase::EscapeAnalysis => c"Escape analysis".as_ptr(),
        MaglevPhase::RangeAnalysis => c"Range analysis".as_ptr(),
        MaglevPhase::AnyUseMarking => c"AnyUseMarking".as_ptr(),
        MaglevPhase::DeadNodeSweeping => c"Dead nodes sweeping".as_ptr(),
        MaglevPhase::DuringRegAlloc => c"During register allocation".as_ptr(),
        MaglevPhase::RegAlloc => c"Register allocation".as_ptr(),
        MaglevPhase::CodeGen => c"Code generation".as_ptr(),
    }
}
