// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/tiering-manager.cc, src/execution/tiering-manager.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::stdout;
use crate::lib::__algorithm::max::max_FlagValue_i32;
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_ee55d;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::flags::base_op_and_T_T_10d27;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::saturated_cast_i32_SaturationDefaultLimits_f64;
use crate::src::baseline::baseline::CanCompileWithBaseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::codegen::compiler::{Compiler, IsMaglevEnabled, IsMaglevOsrEnabled};
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    CachedTieringDecision, ConcurrencyMode, ToString_ConcurrencyMode, cached_tiering_decision, concurrency_mode,
    kRelaxedLoad, kRelaxedStore,
};
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::{
    CodeKind, CodeKindIsUnoptimizedJSFunction, CodeKindToString, code_kind, code_kind_flag,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{PrintF, PrintF__IO_FILE_ptr};

pub type OptimizationReason = u8;
pub mod optimization_reason {
    pub const kDoNotOptimize: u8 = 0;
    pub const kHotAndStable: u8 = 1;
}

pub unsafe fn OptimizationReasonToString(reason: OptimizationReason) -> *const i8 {
    let index = reason as usize;
    *(OptimizationReasonToString_reasons.p() as *mut *const i8).add(index)
}

pub static OptimizationReasonToString_reasons: rt::Global<[*const i8; 2]> =
    rt::Global::new([c"do not optimize".as_ptr(), c"hot and stable".as_ptr()]);

pub unsafe fn op_shl(os: *mut ostream, reason: OptimizationReason) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, OptimizationReasonToString(reason))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizationDecision {
    pub optimization_reason: OptimizationReason,
    pub code_kind: CodeKind,
    pub concurrency_mode: ConcurrencyMode,
}

impl OptimizationDecision {
    #[inline]
    pub unsafe fn Maglev() -> Self {
        // TODO(v8:7700): Consider using another reason here.
        Self::new(optimization_reason::kHotAndStable, code_kind::MAGLEV, concurrency_mode::kConcurrent)
    }

    #[inline]
    pub unsafe fn TurbofanHotAndStable() -> Self {
        Self::new(optimization_reason::kHotAndStable, code_kind::TURBOFAN_JS, concurrency_mode::kConcurrent)
    }

    #[inline]
    pub unsafe fn DoNotOptimize() -> Self {
        // These values don't matter but we have to pass something.
        Self::new(optimization_reason::kDoNotOptimize, code_kind::TURBOFAN_JS, concurrency_mode::kConcurrent)
    }

    #[inline]
    pub unsafe fn should_optimize(self) -> bool { self.optimization_reason != optimization_reason::kDoNotOptimize }

    #[inline]
    pub unsafe fn new(
        optimization_reason: OptimizationReason,
        code_kind: CodeKind,
        concurrency_mode: ConcurrencyMode,
    ) -> Self {
        Self { optimization_reason, code_kind, concurrency_mode }
    }
}

pub unsafe fn TraceInOptimizationQueue(
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    current_code_kind: CodeKind,
) {
    if (*v8_flags.p()).trace_opt_verbose.to_bool() {
        PrintF(
            c"[not marking function %s (%s) for optimization: already queued]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow())).0.get(),
                CodeKindToString(current_code_kind)
            ),
        );
    }
}

pub unsafe fn TraceHeuristicOptimizationDisallowed(function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
    if (*v8_flags.p()).trace_opt_verbose.to_bool() {
        PrintF(c"[not marking function %s for optimization: marked with %%PrepareFunctionForOptimization for manual optimization]\n".as_ptr(), rt::va!(rt::scoped(JSFunction::DebugNameCStr(function.op_arrow())).0.get()));
    }
}

pub unsafe fn TraceRecompile(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    d: OptimizationDecision,
) {
    if (*v8_flags.p()).trace_opt.to_bool() {
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c"[marking ".as_ptr(), rt::va!());
        ShortPrint__IO_FILE_ptr::<1>(function.base.base, CodeTracer_Scope::file(&raw const scope));
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c" for optimization to %s, %s, reason: %s".as_ptr(),
            rt::va!(
                CodeKindToString(d.code_kind),
                ToString_ConcurrencyMode(d.concurrency_mode),
                OptimizationReasonToString(d.optimization_reason)
            ),
        );
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
    }
}

pub unsafe fn TraceManualRecompile(
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    code_kind: CodeKind,
    concurrency_mode: ConcurrencyMode,
) {
    if (*v8_flags.p()).trace_opt.to_bool() {
        PrintF(c"[manually marking ".as_ptr(), rt::va!());
        ShortPrint__IO_FILE_ptr::<1>(function.base.base, *stdout.p());
        PrintF(
            c" for optimization to %s, %s]\n".as_ptr(),
            rt::va!(CodeKindToString(code_kind), ToString_ConcurrencyMode(concurrency_mode)),
        );
    }
}

impl TieringManager {
    pub unsafe fn Optimize(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        d: OptimizationDecision,
    ) {
        TraceRecompile((*this).isolate_, function, d);
        JSFunction::RequestOptimization(function.op_arrow(), (*this).isolate_, d.code_kind, d.concurrency_mode);
    }

    pub unsafe fn MarkForTurboFanOptimization(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::Optimize(this, function, OptimizationDecision::TurbofanHotAndStable());
    }
}

/// Returns true when |function| should be enqueued for sparkplug compilation for
/// the first time.
pub unsafe fn FirstTimeTierUpToSparkplug(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
) -> bool {
    // We request sparkplug even in the presence of a fbv, if we are
    // running ignition and haven't enqueued the function for sparkplug
    // batch compilation yet. This ensures we tier-up to sparkplug when the
    // feedback vector is allocated eagerly (e.g. for logging function
    // events; see JSFunction::InitializeFeedbackCell()).
    !JSFunction::has_feedback_vector(function.op_arrow())
        || (JSFunction::ActiveTierIsIgnition(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate))
            && CanCompileWithBaseline(isolate, JSFunction::shared(function.op_arrow()))
            && SharedFunctionInfo::cached_tiering_decision(JSFunction::shared(function.op_arrow()).op_arrow())
                == cached_tiering_decision::kPending)
}

pub unsafe fn TiersUpToMaglev(code_kind: CodeKind) -> bool {
    IsMaglevEnabled() && CodeKindIsUnoptimizedJSFunction(code_kind)
}

pub unsafe fn TiersUpToMaglev_optional_CodeKind(mut code_kind: __Cr_optional_15d95<u8>) -> bool {
    code_kind.base.base.base.base.base.__Cr_has_value_const_bef97()
        && TiersUpToMaglev(*__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut code_kind))
}

/// Decrease times of interrupt budget underflow, the reason of not setting
/// to INT_MAX is the interrupt budget may overflow when doing add
/// operation for forward jump.
pub const kMaxInterruptBudget: i32 = i32::MAX / 2;

pub unsafe fn ScaleInterruptBudget_isize(invocations: isize, bytecode_length: i32) -> i32 {
    let budget = invocations.wrapping_mul(bytecode_length as isize);
    rt::clamp(budget, 0isize, kMaxInterruptBudget as isize) as i32
}

pub unsafe fn ScaleInterruptBudget(invocations: f64, bytecode_length: i32) -> i32 {
    let budget = invocations * bytecode_length as f64;
    rt::clamp(saturated_cast_i32_SaturationDefaultLimits_f64(budget), 0i32, kMaxInterruptBudget)
}

pub unsafe fn InterruptBudgetFor(
    isolate: *mut Isolate,
    mut code_kind: __Cr_optional_15d95<u8>,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    cached_tiering_decision: CachedTieringDecision,
    bytecode_length: i32,
) -> i32 {
    let existing_request =
        JSFunction::GetRequestedOptimizationIfAny(function.op_arrow(), isolate, concurrency_mode::kConcurrent);
    let maybe_ml_osr =
        IsMaglevOsrEnabled() && __Cr_op_eq_T_T_206_ee55d(&raw const existing_request, &code_kind::MAGLEV);
    let maybe_tf_osr = (*v8_flags.p()).use_osr.to_bool()
        && (__Cr_op_eq_T_T_206_ee55d(&raw const existing_request, &code_kind::TURBOFAN_JS)
            || (code_kind.base.base.base.base.base.__Cr_has_value_const_bef97()
                && *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut code_kind) == code_kind::TURBOFAN_JS));
    let tiering_in_progress = JSFunction::tiering_in_progress(function.op_arrow());
    let osr_tiering_in_progress = JSFunction::osr_tiering_in_progress(function.op_arrow());
    // Avoid interrupts while we're already tiering.
    if tiering_in_progress && !osr_tiering_in_progress {
        return kMaxInterruptBudget;
    }
    // Stretch loop interrupts while tiering is already in progress.
    let osr_factor = if osr_tiering_in_progress {
        rt::f64_to_i32((*v8_flags.p()).invocation_count_for_osr_factor_while_tiering_in_progress.to_f64())
    } else {
        1i32
    } as f64;
    if maybe_tf_osr {
        return ScaleInterruptBudget(
            osr_factor * (*v8_flags.p()).invocation_count_for_osr.to_i32() as f64,
            bytecode_length,
        );
    }
    if maybe_ml_osr {
        return ScaleInterruptBudget(
            osr_factor * (*v8_flags.p()).invocation_count_for_maglev_osr.to_i32() as f64,
            bytecode_length,
        );
    }
    if TiersUpToMaglev_optional_CodeKind(code_kind)
        && !JSFunction::IsTieringRequestedOrInProgress(function.op_arrow(), isolate)
    {
        if (*v8_flags.p()).profile_guided_optimization.to_bool() {
            match cached_tiering_decision {
                cached_tiering_decision::kDelayMaglev => {
                    return ScaleInterruptBudget_isize(
                        ((*max_FlagValue_i32(
                            &raw const (*v8_flags.p()).invocation_count_for_maglev,
                            &raw const (*v8_flags.p()).minimum_invocations_after_ic_update,
                        ))
                        .to_i32() as isize)
                            .wrapping_add((*v8_flags.p()).invocation_count_for_maglev_with_delay.to_i32() as isize),
                        bytecode_length,
                    );
                }
                cached_tiering_decision::kEarlyMaglev | cached_tiering_decision::kEarlyTurbofan => {
                    return ScaleInterruptBudget_isize(
                        (*v8_flags.p()).invocation_count_for_early_optimization.to_i32() as isize,
                        bytecode_length,
                    );
                }
                cached_tiering_decision::kPending
                | cached_tiering_decision::kEarlySparkplug
                | cached_tiering_decision::kNormal => {
                    return ScaleInterruptBudget_isize(
                        (*v8_flags.p()).invocation_count_for_maglev.to_i32() as isize,
                        bytecode_length,
                    );
                }
                _ => {}
            }
            // The enum value is coming from inside the sandbox and while the switch
            // is exhaustive, it's not guaranteed that value is one of the declared
            // values.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        return ScaleInterruptBudget_isize(
            (*v8_flags.p()).invocation_count_for_maglev.to_i32() as isize,
            bytecode_length,
        );
    }
    ScaleInterruptBudget_isize((*v8_flags.p()).invocation_count_for_turbofan.to_i32() as isize, bytecode_length)
}

impl TieringManager {
    /// For use when a JSFunction is available.
    pub unsafe fn InterruptBudgetFor(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        override_active_tier: __Cr_optional_15d95<u8>,
    ) -> i32 {
        let bytecode_length = BytecodeArray::length(
            SharedFunctionInfo::GetBytecodeArray_Isolate(JSFunction::shared(function.op_arrow()).op_arrow(), isolate)
                .op_arrow(),
        );
        if FirstTimeTierUpToSparkplug(isolate, function) {
            return ScaleInterruptBudget_isize(
                (*v8_flags.p()).invocation_count_for_feedback_allocation.to_i32() as isize,
                bytecode_length,
            );
        }
        if bytecode_length > (*v8_flags.p()).max_optimized_bytecode_size.to_i32() {
            return kMaxInterruptBudget;
        }
        InterruptBudgetFor(
            isolate,
            if override_active_tier.__Cr_to_bool_const_b2e93() {
                override_active_tier
            } else {
                JSFunction::GetActiveTier(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate))
            },
            function,
            SharedFunctionInfo::cached_tiering_decision(JSFunction::shared(function.op_arrow()).op_arrow()),
            bytecode_length,
        )
    }
}

pub unsafe fn TrySetOsrUrgency(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    osr_urgency: i32,
) {
    let shared = JSFunction::shared(function.op_arrow());
    if !(*v8_flags.p()).use_osr.to_bool() {
        return;
    }
    if SharedFunctionInfo::optimization_disabled(
        shared.op_arrow(),
        if !(*v8_flags.p()).maglev.to_bool()
            || ((*v8_flags.p()).turbofan.to_bool()
                && JSFunction::ActiveTierIsMaglev(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate)))
        {
            code_kind::TURBOFAN_JS
        } else {
            code_kind::MAGLEV
        },
    ) {
        return;
    }
    // We've passed all checks - bump the OSR urgency.

    let fv = JSFunction::feedback_vector(function.op_arrow());
    if (*v8_flags.p()).trace_osr.to_bool() {
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[OSR - setting osr urgency. function: %s, old urgency: %d, new urgency: %d]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.op_arrow())).0.get(),
                FeedbackVector::osr_urgency(fv.op_arrow()),
                osr_urgency
            ),
        );
    }
    FeedbackVector::set_osr_urgency(fv.op_arrow(), osr_urgency);
}

pub unsafe fn TryIncrementOsrUrgency(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
) {
    let old_urgency = FeedbackVector::osr_urgency(JSFunction::feedback_vector(function.op_arrow()).op_arrow());
    let new_urgency = old_urgency.wrapping_add(1).min(FeedbackVector::kMaxOsrUrgency);
    TrySetOsrUrgency(isolate, function, new_urgency);
}

pub unsafe fn TryRequestOsrAtNextOpportunity(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
) {
    TrySetOsrUrgency(isolate, function, FeedbackVector::kMaxOsrUrgency);
}

impl TieringManager {
    /// After this request, the next JumpLoop will perform OSR.
    pub unsafe fn RequestOsrAtNextOpportunity(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        TryRequestOsrAtNextOpportunity((*this).isolate_, function);
    }

    /// Make the decision whether to optimize the given function, and mark it for
    /// optimization if the decision was 'yes'.
    /// This function is also responsible for bumping the OSR urgency.
    pub unsafe fn MaybeOptimizeFrame(
        this: *mut Self,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        current_code_kind: CodeKind,
    ) {
        let tiering_in_progress = JSFunction::tiering_in_progress(function.op_arrow());
        let osr_in_progress =
            FeedbackVector::osr_tiering_in_progress(JSFunction::feedback_vector(function.op_arrow()).op_arrow());
        // Attenzione! Update this constant in case the condition below changes.
        if tiering_in_progress || osr_in_progress {
            if (*v8_flags.p()).concurrent_recompilation_front_running.to_bool()
                && ((tiering_in_progress
                    && JSFunction::ActiveTierIsMaglev(
                        function.op_arrow(),
                        IsolateForSandbox::new_Isolate((*this).isolate_),
                    ))
                    || (osr_in_progress
                        && FeedbackVector::maybe_has_optimized_osr_code(
                            JSFunction::feedback_vector(function.op_arrow()).op_arrow(),
                        )))
            {
                // TODO(olivf): In the case of Maglev we tried a queue with two
                // priorities, but it seems not actually beneficial. More
                // investigation is needed.
                Isolate::IncreaseConcurrentOptimizationPriority(
                    (*this).isolate_,
                    code_kind::TURBOFAN_JS,
                    JSFunction::shared(function.op_arrow()),
                );
            }
            // Note: This effectively disables further tiering actions (e.g. OSR, or
            // tiering up into Maglev) for the function while it is being compiled.
            TraceInOptimizationQueue(function, current_code_kind);
            return;
        }
        if (*v8_flags.p()).allow_natives_syntax.to_bool()
            && ManualOptimizationTable::IsMarkedForManualOptimization((*this).isolate_, function)
        {
            TraceHeuristicOptimizationDisallowed(function);
            return;
        }
        if SharedFunctionInfo::optimization_disabled(
            JSFunction::shared(function.op_arrow()).op_arrow(),
            if current_code_kind == code_kind::MAGLEV { code_kind::TURBOFAN_JS } else { code_kind::MAGLEV },
        ) {
            return;
        }
        if (*v8_flags.p()).always_osr.to_bool() {
            TryRequestOsrAtNextOpportunity((*this).isolate_, function);
            // Continue below and do a normal optimized compile as well.
        }
        let maglev_osr = IsMaglevOsrEnabled();
        let available_kinds =
            JSFunction::GetAvailableCodeKinds(function.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_));
        let waiting_for_tierup = (current_code_kind < code_kind::TURBOFAN_JS
            && base_op_and_T_T_10d27(available_kinds, code_kind_flag::TURBOFAN_JS).to_i32() != 0)
            || (maglev_osr
                && current_code_kind < code_kind::MAGLEV
                && base_op_and_T_T_10d27(available_kinds, code_kind_flag::MAGLEV).to_i32() != 0);
        // Baseline OSR uses a separate mechanism and must not be considered here,
        // therefore we limit to kOptimizedJSFunctionCodeKindsMask.
        if JSFunction::IsOptimizationRequested(function.op_arrow(), (*this).isolate_) || waiting_for_tierup {
            if maglev_osr
                && current_code_kind == code_kind::MAGLEV
                && ((*v8_flags.p()).osr_from_maglev.to_i32() == 0
                    || Isolate::EfficiencyModeEnabled((*this).isolate_)
                    || Isolate::BatterySaverModeEnabled((*this).isolate_))
            {
                return;
            }
            // OSR kicks in only once we've previously decided to tier up, but we are
            // still in a lower-tier frame (this implies a long-running loop).
            TryIncrementOsrUrgency((*this).isolate_, function);
            // Return unconditionally and don't run through the optimization decision
            // again; we've already decided to tier up previously.
            return;
        }
        let existing_request = JSFunction::GetRequestedOptimizationIfAny(
            function.op_arrow(),
            (*this).isolate_,
            concurrency_mode::kConcurrent,
        );
        let mut d = Self::ShouldOptimize(this, JSFunction::feedback_vector(function.op_arrow()), current_code_kind);
        // We might be stuck in a baseline frame that wants to tier up to Maglev, but
        // is in a loop, and can't OSR, because Maglev doesn't have OSR. Allow it to
        // skip over Maglev by re-checking ShouldOptimize as if we were in Maglev.
        if !Isolate::EfficiencyModeEnabled((*this).isolate_)
            && !maglev_osr
            && d.should_optimize()
            && d.code_kind == code_kind::MAGLEV
        {
            let is_marked_for_maglev_optimization =
                __Cr_op_eq_T_T_206_ee55d(&raw const existing_request, &code_kind::MAGLEV)
                    || base_op_and_T_T_10d27(available_kinds, code_kind_flag::MAGLEV).to_i32() != 0;
            if is_marked_for_maglev_optimization {
                d = Self::ShouldOptimize(this, JSFunction::feedback_vector(function.op_arrow()), code_kind::MAGLEV);
            }
        }
        if Isolate::EfficiencyModeEnabled((*this).isolate_) && d.code_kind != code_kind::TURBOFAN_JS {
            d.concurrency_mode = concurrency_mode::kSynchronous;
        }
        if d.should_optimize() {
            Self::Optimize(this, function, d);
        }
    }

    /// After next tick indicates whether we've precremented the ticks before
    /// calling this function, or whether we're pretending that we already got the
    /// tick.
    pub unsafe fn ShouldOptimize(
        this: *mut Self,
        feedback_vector: internal_Tagged_c3d49<FeedbackVector, Tagged_HeapObject>,
        current_code_kind: CodeKind,
    ) -> OptimizationDecision {
        let shared = FeedbackVector::shared_function_info(feedback_vector.op_arrow());
        if current_code_kind == code_kind::TURBOFAN_JS {
            return OptimizationDecision::DoNotOptimize();
        }
        if TiersUpToMaglev(current_code_kind)
            && SharedFunctionInfo::PassesFilter(shared.op_arrow(), (*v8_flags.p()).maglev_filter.to_i8_ptr())
            && !SharedFunctionInfo::maglev_compilation_failed(shared.op_arrow())
        {
            if (*v8_flags.p()).profile_guided_optimization.to_bool()
                && SharedFunctionInfo::cached_tiering_decision(shared.op_arrow())
                    == cached_tiering_decision::kEarlyTurbofan
            {
                return OptimizationDecision::TurbofanHotAndStable();
            }
            return OptimizationDecision::Maglev();
        }
        if !(*v8_flags.p()).turbofan.to_bool()
            || !SharedFunctionInfo::PassesFilter(shared.op_arrow(), (*v8_flags.p()).turbo_filter.to_i8_ptr())
            || ((*v8_flags.p()).efficiency_mode_disable_turbofan.to_bool()
                && Isolate::EfficiencyModeEnabled((*this).isolate_))
            || Isolate::BatterySaverModeEnabled((*this).isolate_)
        {
            return OptimizationDecision::DoNotOptimize();
        }
        if Isolate::EfficiencyModeEnabled((*this).isolate_)
            && (*v8_flags.p()).efficiency_mode_delay_turbofan_multiply.to_i32() != 0
            && (FeedbackVector::invocation_count(feedback_vector.op_arrow()) as isize)
                < ((*v8_flags.p()).invocation_count_for_turbofan.to_i32() as isize)
                    .wrapping_mul((*v8_flags.p()).efficiency_mode_delay_turbofan_multiply.to_i32() as isize)
        {
            return OptimizationDecision::DoNotOptimize();
        }
        let bytecode = SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow(), (*this).isolate_);
        if BytecodeArray::length(bytecode.op_arrow()) > (*v8_flags.p()).max_optimized_bytecode_size.to_i32() {
            return OptimizationDecision::DoNotOptimize();
        }
        OptimizationDecision::TurbofanHotAndStable()
    }
}

pub unsafe fn ShouldResetInterruptBudgetByICChange(cached_tiering_decision: CachedTieringDecision) -> bool {
    match cached_tiering_decision {
        cached_tiering_decision::kEarlyMaglev | cached_tiering_decision::kEarlyTurbofan => return false,
        cached_tiering_decision::kPending
        | cached_tiering_decision::kEarlySparkplug
        | cached_tiering_decision::kDelayMaglev
        | cached_tiering_decision::kNormal => return true,
        _ => {}
    }
    // The enum value is coming from inside the sandbox and while the switch is
    // exhaustive, it's not guaranteed that value is one of the declared values.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl TieringManager {
    pub unsafe fn NotifyICChanged(this: *mut Self, vector: internal_Tagged_c3d49<FeedbackVector, Tagged_HeapObject>) {
        let code_kind: CodeKind = if SharedFunctionInfo::HasBaselineCode(
            FeedbackVector::shared_function_info(vector.op_arrow()).op_arrow(),
        ) {
            code_kind::BASELINE
        } else {
            code_kind::INTERPRETED_FUNCTION
        };
        if code_kind == code_kind::INTERPRETED_FUNCTION
            && CanCompileWithBaseline((*this).isolate_, FeedbackVector::shared_function_info(vector.op_arrow()))
            && SharedFunctionInfo::cached_tiering_decision(
                FeedbackVector::shared_function_info(vector.op_arrow()).op_arrow(),
            ) == cached_tiering_decision::kPending
        {
            // Don't delay tier-up if we haven't tiered up to baseline yet, but will --
            // baseline code is feedback independent.
            return;
        }
        let decision = Self::ShouldOptimize(this, vector, code_kind);
        if decision.should_optimize() {
            let shared = FeedbackVector::shared_function_info(vector.op_arrow());
            let bytecode_length = BytecodeArray::length(
                SharedFunctionInfo::GetBytecodeArray_Isolate(shared.op_arrow(), (*this).isolate_).op_arrow(),
            );
            let cell = FeedbackVector::parent_feedback_cell(vector.op_arrow());
            let invocations = (*v8_flags.p()).minimum_invocations_after_ic_update.value().max(1);
            let bytecodes = bytecode_length.min(rt::div(kMaxInterruptBudget, invocations)).max(1);
            let new_budget = ScaleInterruptBudget_isize(invocations as isize, bytecodes);
            let current_budget = FeedbackCell::interrupt_budget(cell.op_arrow());
            if (*v8_flags.p()).profile_guided_optimization.to_bool()
                && SharedFunctionInfo::cached_tiering_decision(shared.op_arrow())
                    <= cached_tiering_decision::kEarlySparkplug
            {
                if (FeedbackVector::invocation_count_before_stable(vector.op_arrow()) as i32)
                    < (*v8_flags.p()).invocation_count_for_early_optimization.to_i32()
                {
                    // Record how many invocation count were consumed before the last IC
                    // change.
                    let new_invocation_count_before_stable: i32 =
                        if FeedbackVector::interrupt_budget_reset_by_ic_change(vector.op_arrow()) {
                            // Initial interrupt budget is
                            // v8_flags.minimum_invocations_after_ic_update * bytecodes
                            let new_consumed_budget = (new_budget as isize).wrapping_sub(current_budget as isize);
                            (FeedbackVector::invocation_count_before_stable_RelaxedLoadTag(
                                vector.op_arrow(),
                                kRelaxedLoad,
                            ) as i32)
                                .wrapping_add(saturated_cast_i32_SaturationDefaultLimits_f64(rt::math::ceil(
                                    new_consumed_budget as f64 / bytecodes as f64,
                                )))
                        } else {
                            // Initial interrupt budget is
                            // v8_flags.invocation_count_for_{maglev|turbofan} * bytecodes
                            let total_consumed_budget = ((*if IsMaglevEnabled() {
                                &raw mut (*v8_flags.p()).invocation_count_for_maglev
                            } else {
                                &raw mut (*v8_flags.p()).invocation_count_for_turbofan
                            })
                            .to_i32() as isize)
                                .wrapping_mul(bytecodes as isize)
                                .wrapping_sub(current_budget as isize);
                            saturated_cast_i32_SaturationDefaultLimits_f64(rt::math::ceil(
                                total_consumed_budget as f64 / bytecodes as f64,
                            ))
                        };
                    if new_invocation_count_before_stable
                        >= (*v8_flags.p()).invocation_count_for_early_optimization.to_i32()
                    {
                        FeedbackVector::set_invocation_count_before_stable(
                            vector.op_arrow(),
                            (*v8_flags.p()).invocation_count_for_early_optimization.to_i32() as u8,
                            kRelaxedStore,
                        );
                        SharedFunctionInfo::set_cached_tiering_decision(
                            shared.op_arrow(),
                            cached_tiering_decision::kNormal,
                        );
                    } else {
                        FeedbackVector::set_invocation_count_before_stable(
                            vector.op_arrow(),
                            new_invocation_count_before_stable as u8,
                            kRelaxedStore,
                        );
                    }
                } else {
                    SharedFunctionInfo::set_cached_tiering_decision(
                        shared.op_arrow(),
                        cached_tiering_decision::kNormal,
                    );
                }
            }
            if !(*v8_flags.p()).profile_guided_optimization.to_bool()
                || ShouldResetInterruptBudgetByICChange(SharedFunctionInfo::cached_tiering_decision(shared.op_arrow()))
            {
                if new_budget > current_budget {
                    if (*v8_flags.p()).trace_opt_verbose.to_bool() {
                        PrintF(
                            c"[delaying optimization of %s, IC changed]\n".as_ptr(),
                            rt::va!(rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get()),
                        );
                    }
                    FeedbackVector::set_interrupt_budget_reset_by_ic_change(vector.op_arrow(), true);
                    FeedbackCell::set_interrupt_budget(cell.op_arrow(), new_budget);
                }
            }
        }
    }
}

impl TieringManager_OnInterruptTickScope {
    pub unsafe fn ctor(this: *mut Self) { _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(); }
}

impl TieringManager {
    pub unsafe fn OnInterruptTick(this: *mut Self, function: DirectHandle<JSFunction>, code_kind: CodeKind) {
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            (*this).isolate_,
        );
        // Remember whether the function had a vector at this point. This is
        // relevant later since the configuration 'Ignition without a vector' can be
        // considered a tier on its own. We begin tiering up to tiers higher than
        // Sparkplug only when reaching this point *with* a feedback vector.
        let had_feedback_vector =
            JSFunction::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let first_time_tiered_up_to_sparkplug =
            FirstTimeTierUpToSparkplug((*this).isolate_, function.internal_op_deref_const_6bcd5());
        // We don't want to trigger GC in the middle of OSR, so do not build a
        // baseline code for such case.
        let maybe_had_optimized_osr_code = had_feedback_vector
            && FeedbackVector::maybe_has_optimized_osr_code(
                JSFunction::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            );
        let compile_sparkplug = CanCompileWithBaseline(
            (*this).isolate_,
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ) && JSFunction::ActiveTierIsIgnition(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        ) && !maybe_had_optimized_osr_code;
        // Ensure that the feedback vector has been allocated.
        if !had_feedback_vector {
            if compile_sparkplug
                && SharedFunctionInfo::cached_tiering_decision(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ) == cached_tiering_decision::kPending
            {
                // Mark the function as compiled with sparkplug before the feedback
                // vector is created to initialize the interrupt budget for the next
                // tier.
                SharedFunctionInfo::set_cached_tiering_decision(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    cached_tiering_decision::kEarlySparkplug,
                );
            }
            JSFunction::CreateAndAttachFeedbackVector((*this).isolate_, function, &raw mut is_compiled_scope);
            // Also initialize the invocation count here. This is only really needed
            // for OSR. When we OSR functions with lazy feedback allocation we want to
            // have a non zero invocation count so we can inline functions.
            FeedbackVector::set_invocation_count(
                JSFunction::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                1,
                kRelaxedStore,
            );
        }
        // TODO(jgruber): Consider integrating this into a linear tiering system
        // controlled by TieringState in which the order is always
        // Ignition-Sparkplug-Turbofan, and only a single tierup is requested at
        // once.
        // It's unclear whether this is possible and/or makes sense - for example,
        // batching compilation can introduce arbitrary latency between the SP
        // compile request and fulfillment, which doesn't work with strictly linear
        // tiering.
        if compile_sparkplug {
            if (*v8_flags.p()).baseline_batch_compilation.to_bool() {
                BaselineBatchCompiler::EnqueueFunction(Isolate::baseline_batch_compiler((*this).isolate_), function);
            } else {
                let mut inner_is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    (*this).isolate_,
                );
                Compiler::CompileBaseline(
                    (*this).isolate_,
                    function,
                    Compiler::CLEAR_EXCEPTION,
                    &raw mut inner_is_compiled_scope,
                );
            }
        }
        // We only tier up beyond sparkplug if we already had a feedback vector.
        if first_time_tiered_up_to_sparkplug {
            // If we didn't have a feedback vector, the interrupt budget has already
            // been set by JSFunction::CreateAndAttachFeedbackVector, so no need to
            // set it again.
            if had_feedback_vector {
                if SharedFunctionInfo::cached_tiering_decision(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ) == cached_tiering_decision::kPending
                {
                    SharedFunctionInfo::set_cached_tiering_decision(
                        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        cached_tiering_decision::kEarlySparkplug,
                    );
                }
                JSFunction::SetInterruptBudget(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                    budget_modification::kRaise,
                    __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                );
            }
            return;
        }
        // Don't tier up if Turbofan is disabled.
        // TODO(jgruber): Update this for a multi-tier world.
        if !Isolate::use_optimizer((*this).isolate_) {
            JSFunction::SetInterruptBudget(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
                budget_modification::kRaise,
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            return;
        }
        // --- We've decided to proceed for now. ---

        rt::local!(scope, TieringManager_OnInterruptTickScope);
        TieringManager_OnInterruptTickScope::ctor(scope);
        let function_obj = function.internal_op_deref_const_6bcd5();
        Self::MaybeOptimizeFrame(this, function_obj, code_kind);
        // Make sure to set the interrupt budget after maybe starting an optimization,
        // so that the interrupt budget size takes into account tiering state.
        JSFunction::SetInterruptBudget(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            budget_modification::kRaise,
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TieringManager {
    pub isolate_: *mut Isolate,
}

impl TieringManager {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TieringManager_OnInterruptTickScope {
    pub no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}
