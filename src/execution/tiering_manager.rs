// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/tiering-manager.cc, src/execution/tiering-manager.h

use crate::imports::stdout;
use crate::lib::algorithm::max;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::flags::bitand_4;
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED, SaturateFastOpF64, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler, is_maglev_enabled, is_maglev_osr_enabled};
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    CachedTieringDecision, ConcurrencyMode, INT32_SIZE, RELAXED_LOAD, RELAXED_STORE, to_string_concurrency_mode,
};
use crate::src::copies::lib::optional::eq_value_code_kind;
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::{CodeKind, code_kind_flag, code_kind_is_unoptimized_js_function, code_kind_to_string};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::short_print;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{printf, printf_io_file};
#[cfg(feature = "dchecks")]
use crate::{src::copies::lib::optional::ne_value_code_kind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TieringManager {
    pub isolate: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnInterruptTickScope {
    pub no_gc: DisallowGarbageCollection,
}

impl TieringManager {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate } }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OptimizationReason {
    DoNotOptimize,
    HotAndStable,
}

pub unsafe fn optimization_reason_to_string(reason: OptimizationReason) -> *const i8 {
    let index = reason as usize;
    rt::dcheck!(index < rt::len(OPTIMIZATION_REASON_TO_STRING_REASONS.p()));
    *(OPTIMIZATION_REASON_TO_STRING_REASONS.p() as *mut *const i8).add(index)
}

pub static OPTIMIZATION_REASON_TO_STRING_REASONS: rt::Global<[*const i8; 2]> =
    rt::Global::new([c"do not optimize".as_ptr(), c"hot and stable".as_ptr()]);

pub unsafe fn print_optimization_reason(os: *mut ostream, reason: OptimizationReason) -> *mut ostream {
    print_str(os, optimization_reason_to_string(reason))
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
    pub unsafe fn maglev() -> Self {
        // TODO(v8:7700): Consider using another reason here.
        Self::new(OptimizationReason::HotAndStable, CodeKind::MAGLEV, ConcurrencyMode::Concurrent)
    }

    #[inline]
    pub unsafe fn turbofan_hot_and_stable() -> Self {
        Self::new(OptimizationReason::HotAndStable, CodeKind::TURBOFAN_JS, ConcurrencyMode::Concurrent)
    }

    #[inline]
    pub unsafe fn do_not_optimize() -> Self {
        // These values don't matter but we have to pass something.
        Self::new(OptimizationReason::DoNotOptimize, CodeKind::TURBOFAN_JS, ConcurrencyMode::Concurrent)
    }

    #[inline]
    pub unsafe fn should_optimize(self) -> bool {
        !matches!(self.optimization_reason, OptimizationReason::DoNotOptimize)
    }

    #[inline]
    pub unsafe fn new(
        optimization_reason: OptimizationReason,
        code_kind: CodeKind,
        concurrency_mode: ConcurrencyMode,
    ) -> Self {
        Self { optimization_reason, code_kind, concurrency_mode }
    }
}

// Since we pass by value:
const _: () = assert!(size_of::<OptimizationDecision>() <= INT32_SIZE as usize);

pub unsafe fn trace_in_optimization_queue(function: Tagged<JSFunction>, current_code_kind: CodeKind) {
    if V8_FLAGS.trace_opt_verbose.to_value() {
        printf(
            c"[not marking function %s (%s) for optimization: already queued]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow())).0.get(),
                code_kind_to_string(current_code_kind)
            ),
        );
    }
}

pub unsafe fn trace_heuristic_optimization_disallowed(function: Tagged<JSFunction>) {
    if V8_FLAGS.trace_opt_verbose.to_value() {
        printf(c"[not marking function %s for optimization: marked with %%PrepareFunctionForOptimization for manual optimization]\n".as_ptr(), rt::va!(rt::scoped(JSFunction::debug_name_c_str(function.arrow())).0.get()));
    }
}

pub unsafe fn trace_recompile(isolate: *mut Isolate, function: Tagged<JSFunction>, d: OptimizationDecision) {
    if V8_FLAGS.trace_opt.to_value() {
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        printf_io_file(CodeTracerScope::file(&raw const scope), c"[marking ".as_ptr(), rt::va!());
        short_print(function.base.base, CodeTracerScope::file(&raw const scope));
        printf_io_file(
            CodeTracerScope::file(&raw const scope),
            c" for optimization to %s, %s, reason: %s".as_ptr(),
            rt::va!(
                code_kind_to_string(d.code_kind),
                to_string_concurrency_mode(d.concurrency_mode),
                optimization_reason_to_string(d.optimization_reason)
            ),
        );
        printf_io_file(CodeTracerScope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
    }
}

pub unsafe fn trace_manual_recompile(
    function: Tagged<JSFunction>,
    code_kind: CodeKind,
    concurrency_mode: ConcurrencyMode,
) {
    if V8_FLAGS.trace_opt.to_value() {
        printf(c"[manually marking ".as_ptr(), rt::va!());
        short_print(function.base.base, *stdout.p());
        printf(
            c" for optimization to %s, %s]\n".as_ptr(),
            rt::va!(code_kind_to_string(code_kind), to_string_concurrency_mode(concurrency_mode)),
        );
    }
}

impl TieringManager {
    pub unsafe fn optimize(this: *mut Self, function: Tagged<JSFunction>, d: OptimizationDecision) {
        rt::dcheck!(d.should_optimize());
        trace_recompile((*this).isolate, function, d);
        JSFunction::request_optimization(function.arrow(), (*this).isolate, d.code_kind, d.concurrency_mode);
    }

    pub unsafe fn mark_for_turbo_fan_optimization(this: *mut Self, function: Tagged<JSFunction>) {
        Self::optimize(this, function, OptimizationDecision::turbofan_hot_and_stable());
    }
}

/// Returns true when |function| should be enqueued for sparkplug compilation for
/// the first time.
pub unsafe fn first_time_tier_up_to_sparkplug(isolate: *mut Isolate, function: Tagged<JSFunction>) -> bool {
    // We request sparkplug even in the presence of a fbv, if we are
    // running ignition and haven't enqueued the function for sparkplug
    // batch compilation yet. This ensures we tier-up to sparkplug when the
    // feedback vector is allocated eagerly (e.g. for logging function
    // events; see JSFunction::initialize_feedback_cell()).
    !JSFunction::has_feedback_vector(function.arrow())
        || (JSFunction::active_tier_is_ignition(function.arrow(), IsolateForSandbox::new(isolate))
            && can_compile_with_baseline(isolate, JSFunction::shared(function.arrow()))
            && matches!(
                SharedFunctionInfo::cached_tiering_decision(JSFunction::shared(function.arrow()).arrow()),
                CachedTieringDecision::Pending
            ))
}

pub unsafe fn tiers_up_to_maglev(code_kind: CodeKind) -> bool {
    is_maglev_enabled() && code_kind_is_unoptimized_js_function(code_kind)
}

pub unsafe fn tiers_up_to_maglev_optional(mut code_kind: optional<CodeKind>) -> bool {
    code_kind.base.base.base.base.base.has_value() && tiers_up_to_maglev(*optional::value_mut(&raw mut code_kind))
}

/// Decrease times of interrupt budget underflow, the reason of not setting
/// to INT_MAX is the interrupt budget may overflow when doing add
/// operation for forward jump.
pub const MAX_INTERRUPT_BUDGET: i32 = i32::MAX / 2;

pub unsafe fn scale_interrupt_budget(invocations: isize, bytecode_length: i32) -> i32 {
    let budget = invocations.wrapping_mul(bytecode_length as isize);
    rt::clamp(budget, 0isize, MAX_INTERRUPT_BUDGET as isize) as i32
}

pub unsafe fn scale_interrupt_budget_f64(invocations: f64, bytecode_length: i32) -> i32 {
    let budget = invocations * bytecode_length as f64;
    rt::clamp(
        saturated_cast::<
            i32,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED },
            SaturateFastOpF64<i32>,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(budget),
        0i32,
        MAX_INTERRUPT_BUDGET,
    )
}

pub unsafe fn interrupt_budget_for(
    isolate: *mut Isolate,
    mut code_kind: optional<CodeKind>,
    function: Tagged<JSFunction>,
    cached_tiering_decision: CachedTieringDecision,
    bytecode_length: i32,
) -> i32 {
    let existing_request =
        JSFunction::get_requested_optimization_if_any(function.arrow(), isolate, ConcurrencyMode::Concurrent);
    let maybe_ml_osr = is_maglev_osr_enabled() && eq_value_code_kind(&raw const existing_request, &CodeKind::MAGLEV);
    let maybe_tf_osr = V8_FLAGS.use_osr.to_value()
        && (eq_value_code_kind(&raw const existing_request, &CodeKind::TURBOFAN_JS)
            || (code_kind.base.base.base.base.base.has_value()
                && matches!(*optional::value_mut(&raw mut code_kind), CodeKind::TURBOFAN_JS)));
    let tiering_in_progress = JSFunction::tiering_in_progress(function.arrow());
    let osr_tiering_in_progress = JSFunction::osr_tiering_in_progress(function.arrow());
    // Avoid interrupts while we're already tiering.
    if tiering_in_progress && !osr_tiering_in_progress {
        return MAX_INTERRUPT_BUDGET;
    }
    // Stretch loop interrupts while tiering is already in progress.
    let osr_factor = if osr_tiering_in_progress {
        rt::f64_to_i32(V8_FLAGS.invocation_count_for_osr_factor_while_tiering_in_progress.to_value())
    } else {
        1i32
    } as f64;
    if maybe_tf_osr {
        return scale_interrupt_budget_f64(
            osr_factor * V8_FLAGS.invocation_count_for_osr.to_value() as f64,
            bytecode_length,
        );
    }
    if maybe_ml_osr {
        return scale_interrupt_budget_f64(
            osr_factor * V8_FLAGS.invocation_count_for_maglev_osr.to_value() as f64,
            bytecode_length,
        );
    }
    if tiers_up_to_maglev_optional(code_kind)
        && !JSFunction::is_tiering_requested_or_in_progress(function.arrow(), isolate)
    {
        if V8_FLAGS.profile_guided_optimization.to_value() {
            match cached_tiering_decision {
                CachedTieringDecision::DelayMaglev => {
                    return scale_interrupt_budget(
                        ((*max(
                            &raw const (*V8_FLAGS.p()).invocation_count_for_maglev,
                            &raw const (*V8_FLAGS.p()).minimum_invocations_after_ic_update,
                        ))
                        .to_value() as isize)
                            .wrapping_add(V8_FLAGS.invocation_count_for_maglev_with_delay.to_value() as isize),
                        bytecode_length,
                    );
                }
                CachedTieringDecision::EarlyMaglev | CachedTieringDecision::EarlyTurbofan => {
                    return scale_interrupt_budget(
                        V8_FLAGS.invocation_count_for_early_optimization.to_value() as isize,
                        bytecode_length,
                    );
                }
                CachedTieringDecision::Pending
                | CachedTieringDecision::EarlySparkplug
                | CachedTieringDecision::Normal => {
                    return scale_interrupt_budget(
                        V8_FLAGS.invocation_count_for_maglev.to_value() as isize,
                        bytecode_length,
                    );
                }
            }
        }
        return scale_interrupt_budget(V8_FLAGS.invocation_count_for_maglev.to_value() as isize, bytecode_length);
    }
    scale_interrupt_budget(V8_FLAGS.invocation_count_for_turbofan.to_value() as isize, bytecode_length)
}

impl TieringManager {
    /// For use when a JSFunction is available.
    pub unsafe fn interrupt_budget_for(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        override_active_tier: optional<CodeKind>,
    ) -> i32 {
        // DCHECK(function->shared()->is_compiled());
        let bytecode_length = BytecodeArray::length(
            SharedFunctionInfo::get_bytecode_array_isolate(JSFunction::shared(function.arrow()).arrow(), isolate)
                .arrow(),
        );
        if first_time_tier_up_to_sparkplug(isolate, function) {
            return scale_interrupt_budget(
                V8_FLAGS.invocation_count_for_feedback_allocation.to_value() as isize,
                bytecode_length,
            );
        }
        // DCHECK(function->has_feedback_vector());
        if bytecode_length > V8_FLAGS.max_optimized_bytecode_size.to_value() {
            return MAX_INTERRUPT_BUDGET;
        }
        interrupt_budget_for(
            isolate,
            if override_active_tier.to_bool() {
                override_active_tier
            } else {
                JSFunction::get_active_tier(function.arrow(), IsolateForSandbox::new(isolate))
            },
            function,
            SharedFunctionInfo::cached_tiering_decision(JSFunction::shared(function.arrow()).arrow()),
            bytecode_length,
        )
    }
}

pub unsafe fn try_set_osr_urgency(isolate: *mut Isolate, function: Tagged<JSFunction>, osr_urgency: i32) {
    let shared = JSFunction::shared(function.arrow());
    if !V8_FLAGS.use_osr.to_value() {
        return;
    }
    if SharedFunctionInfo::optimization_disabled(
        shared.arrow(),
        if !V8_FLAGS.maglev.to_value()
            || (V8_FLAGS.turbofan.to_value()
                && JSFunction::active_tier_is_maglev(function.arrow(), IsolateForSandbox::new(isolate)))
        {
            CodeKind::TURBOFAN_JS
        } else {
            CodeKind::MAGLEV
        },
    ) {
        return;
    }
    // We've passed all checks - bump the OSR urgency.

    let fv = JSFunction::feedback_vector(function.arrow());
    if V8_FLAGS.trace_osr.to_value() {
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        printf_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[OSR - setting osr urgency. function: %s, old urgency: %d, new urgency: %d]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::debug_name_c_str(function.arrow())).0.get(),
                FeedbackVector::osr_urgency(fv.arrow()),
                osr_urgency
            ),
        );
    }
    // DCHECK_GE(osr_urgency, fv->osr_urgency());  // Never lower urgency here.
    FeedbackVector::set_osr_urgency(fv.arrow(), osr_urgency);
}

pub unsafe fn try_increment_osr_urgency(isolate: *mut Isolate, function: Tagged<JSFunction>) {
    let old_urgency = FeedbackVector::osr_urgency(JSFunction::feedback_vector(function.arrow()).arrow());
    let new_urgency = old_urgency.wrapping_add(1).min(FeedbackVector::MAX_OSR_URGENCY);
    try_set_osr_urgency(isolate, function, new_urgency);
}

pub unsafe fn try_request_osr_at_next_opportunity(isolate: *mut Isolate, function: Tagged<JSFunction>) {
    try_set_osr_urgency(isolate, function, FeedbackVector::MAX_OSR_URGENCY);
}

impl TieringManager {
    /// After this request, the next JumpLoop will perform OSR.
    pub unsafe fn request_osr_at_next_opportunity(this: *mut Self, function: Tagged<JSFunction>) {
        try_request_osr_at_next_opportunity((*this).isolate, function);
    }

    /// Make the decision whether to optimize the given function, and mark it for
    /// optimization if the decision was 'yes'.
    /// This function is also responsible for bumping the OSR urgency.
    pub unsafe fn maybe_optimize_frame(this: *mut Self, function: Tagged<JSFunction>, current_code_kind: CodeKind) {
        let tiering_in_progress = JSFunction::tiering_in_progress(function.arrow());
        let osr_in_progress =
            FeedbackVector::osr_tiering_in_progress(JSFunction::feedback_vector(function.arrow()).arrow());
        // Attenzione! Update this constant in case the condition below changes.
        if tiering_in_progress || osr_in_progress {
            if V8_FLAGS.concurrent_recompilation_front_running.to_value()
                && ((tiering_in_progress
                    && JSFunction::active_tier_is_maglev(function.arrow(), IsolateForSandbox::new((*this).isolate)))
                    || (osr_in_progress
                        && FeedbackVector::maybe_has_optimized_osr_code(
                            JSFunction::feedback_vector(function.arrow()).arrow(),
                        )))
            {
                // TODO(olivf): In the case of Maglev we tried a queue with two
                // priorities, but it seems not actually beneficial. More
                // investigation is needed.
                Isolate::increase_concurrent_optimization_priority(
                    (*this).isolate,
                    CodeKind::TURBOFAN_JS,
                    JSFunction::shared(function.arrow()),
                );
            }
            // Note: This effectively disables further tiering actions (e.g. OSR, or
            // tiering up into Maglev) for the function while it is being compiled.
            trace_in_optimization_queue(function, current_code_kind);
            return;
        }
        if V8_FLAGS.allow_natives_syntax.to_value()
            && ManualOptimizationTable::is_marked_for_manual_optimization((*this).isolate, function)
        {
            trace_heuristic_optimization_disallowed(function);
            return;
        }
        if SharedFunctionInfo::optimization_disabled(
            JSFunction::shared(function.arrow()).arrow(),
            if matches!(current_code_kind, CodeKind::MAGLEV) { CodeKind::TURBOFAN_JS } else { CodeKind::MAGLEV },
        ) {
            return;
        }
        if V8_FLAGS.always_osr.to_value() {
            try_request_osr_at_next_opportunity((*this).isolate, function);
            // Continue below and do a normal optimized compile as well.
        }
        let maglev_osr = is_maglev_osr_enabled();
        let available_kinds =
            JSFunction::get_available_code_kinds(function.arrow(), IsolateForSandbox::new((*this).isolate));
        let waiting_for_tierup = ((current_code_kind as u8) < CodeKind::TURBOFAN_JS as u8
            && bitand_4(available_kinds, code_kind_flag::TURBOFAN_JS).to_mask_type() != 0)
            || (maglev_osr
                && (current_code_kind as u8) < CodeKind::MAGLEV as u8
                && bitand_4(available_kinds, code_kind_flag::MAGLEV).to_mask_type() != 0);
        // Baseline OSR uses a separate mechanism and must not be considered here,
        // therefore we limit to OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK.
        if JSFunction::is_optimization_requested(function.arrow(), (*this).isolate) || waiting_for_tierup {
            if maglev_osr
                && matches!(current_code_kind, CodeKind::MAGLEV)
                && (V8_FLAGS.osr_from_maglev.to_value() == 0
                    || Isolate::efficiency_mode_enabled((*this).isolate)
                    || Isolate::battery_saver_mode_enabled((*this).isolate))
            {
                return;
            }
            // OSR kicks in only once we've previously decided to tier up, but we are
            // still in a lower-tier frame (this implies a long-running loop).
            try_increment_osr_urgency((*this).isolate, function);
            // Return unconditionally and don't run through the optimization decision
            // again; we've already decided to tier up previously.
            return;
        }
        let existing_request = JSFunction::get_requested_optimization_if_any(
            function.arrow(),
            (*this).isolate,
            ConcurrencyMode::Concurrent,
        );
        rt::dcheck!(ne_value_code_kind(&raw const existing_request, &CodeKind::TURBOFAN_JS));
        // DCHECK(!function->has_available_code_kind(isolate, CodeKind::TURBOFAN_JS));
        let mut d = Self::should_optimize(this, JSFunction::feedback_vector(function.arrow()), current_code_kind);
        // We might be stuck in a baseline frame that wants to tier up to Maglev, but
        // is in a loop, and can't OSR, because Maglev doesn't have OSR. Allow it to
        // skip over Maglev by re-checking should_optimize as if we were in Maglev.
        if !Isolate::efficiency_mode_enabled((*this).isolate)
            && !maglev_osr
            && d.should_optimize()
            && matches!(d.code_kind, CodeKind::MAGLEV)
        {
            let is_marked_for_maglev_optimization = eq_value_code_kind(&raw const existing_request, &CodeKind::MAGLEV)
                || bitand_4(available_kinds, code_kind_flag::MAGLEV).to_mask_type() != 0;
            if is_marked_for_maglev_optimization {
                d = Self::should_optimize(this, JSFunction::feedback_vector(function.arrow()), CodeKind::MAGLEV);
            }
        }
        if Isolate::efficiency_mode_enabled((*this).isolate) && !matches!(d.code_kind, CodeKind::TURBOFAN_JS) {
            d.concurrency_mode = ConcurrencyMode::Synchronous;
        }
        if d.should_optimize() {
            Self::optimize(this, function, d);
        }
    }

    /// After next tick indicates whether we've precremented the ticks before
    /// calling this function, or whether we're pretending that we already got the
    /// tick.
    pub unsafe fn should_optimize(
        this: *mut Self,
        feedback_vector: Tagged<FeedbackVector>,
        current_code_kind: CodeKind,
    ) -> OptimizationDecision {
        let shared = FeedbackVector::shared_function_info(feedback_vector.arrow());
        if matches!(current_code_kind, CodeKind::TURBOFAN_JS) {
            return OptimizationDecision::do_not_optimize();
        }
        if tiers_up_to_maglev(current_code_kind)
            && SharedFunctionInfo::passes_filter(shared.arrow(), V8_FLAGS.maglev_filter.to_value())
            && !SharedFunctionInfo::maglev_compilation_failed(shared.arrow())
        {
            if V8_FLAGS.profile_guided_optimization.to_value()
                && matches!(
                    SharedFunctionInfo::cached_tiering_decision(shared.arrow()),
                    CachedTieringDecision::EarlyTurbofan
                )
            {
                return OptimizationDecision::turbofan_hot_and_stable();
            }
            return OptimizationDecision::maglev();
        }
        if !V8_FLAGS.turbofan.to_value()
            || !SharedFunctionInfo::passes_filter(shared.arrow(), V8_FLAGS.turbo_filter.to_value())
            || (V8_FLAGS.efficiency_mode_disable_turbofan.to_value()
                && Isolate::efficiency_mode_enabled((*this).isolate))
            || Isolate::battery_saver_mode_enabled((*this).isolate)
        {
            return OptimizationDecision::do_not_optimize();
        }
        if Isolate::efficiency_mode_enabled((*this).isolate)
            && V8_FLAGS.efficiency_mode_delay_turbofan_multiply.to_value() != 0
            && (FeedbackVector::invocation_count(feedback_vector.arrow()) as isize)
                < (V8_FLAGS.invocation_count_for_turbofan.to_value() as isize)
                    .wrapping_mul(V8_FLAGS.efficiency_mode_delay_turbofan_multiply.to_value() as isize)
        {
            return OptimizationDecision::do_not_optimize();
        }
        let bytecode = SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow(), (*this).isolate);
        if BytecodeArray::length(bytecode.arrow()) > V8_FLAGS.max_optimized_bytecode_size.to_value() {
            return OptimizationDecision::do_not_optimize();
        }
        OptimizationDecision::turbofan_hot_and_stable()
    }
}

pub unsafe fn should_reset_interrupt_budget_by_ic_change(cached_tiering_decision: CachedTieringDecision) -> bool {
    match cached_tiering_decision {
        CachedTieringDecision::EarlyMaglev | CachedTieringDecision::EarlyTurbofan => false,
        CachedTieringDecision::Pending
        | CachedTieringDecision::EarlySparkplug
        | CachedTieringDecision::DelayMaglev
        | CachedTieringDecision::Normal => true,
    }
}

impl TieringManager {
    pub unsafe fn notify_ic_changed(this: *mut Self, vector: Tagged<FeedbackVector>) {
        let code_kind: CodeKind =
            if SharedFunctionInfo::has_baseline_code(FeedbackVector::shared_function_info(vector.arrow()).arrow()) {
                CodeKind::BASELINE
            } else {
                CodeKind::INTERPRETED_FUNCTION
            };
        if matches!(code_kind, CodeKind::INTERPRETED_FUNCTION)
            && can_compile_with_baseline((*this).isolate, FeedbackVector::shared_function_info(vector.arrow()))
            && matches!(
                SharedFunctionInfo::cached_tiering_decision(
                    FeedbackVector::shared_function_info(vector.arrow()).arrow()
                ),
                CachedTieringDecision::Pending
            )
        {
            // Don't delay tier-up if we haven't tiered up to baseline yet, but will --
            // baseline code is feedback independent.
            return;
        }
        let decision = Self::should_optimize(this, vector, code_kind);
        if decision.should_optimize() {
            let shared = FeedbackVector::shared_function_info(vector.arrow());
            let bytecode_length = BytecodeArray::length(
                SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow(), (*this).isolate).arrow(),
            );
            let cell = FeedbackVector::parent_feedback_cell(vector.arrow());
            let invocations = V8_FLAGS.minimum_invocations_after_ic_update.value().max(1);
            let bytecodes = bytecode_length.min(rt::div(MAX_INTERRUPT_BUDGET, invocations)).max(1);
            let new_budget = scale_interrupt_budget(invocations as isize, bytecodes);
            let current_budget = FeedbackCell::interrupt_budget(cell.arrow());
            if V8_FLAGS.profile_guided_optimization.to_value()
                && SharedFunctionInfo::cached_tiering_decision(shared.arrow()) as i32
                    <= CachedTieringDecision::EarlySparkplug as i32
            {
                if (FeedbackVector::invocation_count_before_stable(vector.arrow()) as i32)
                    < V8_FLAGS.invocation_count_for_early_optimization.to_value()
                {
                    // Record how many invocation count were consumed before the last IC
                    // change.
                    let new_invocation_count_before_stable: i32 =
                        if FeedbackVector::interrupt_budget_reset_by_ic_change(vector.arrow()) {
                            // Initial interrupt budget is
                            // v8_flags.minimum_invocations_after_ic_update * bytecodes
                            let new_consumed_budget = (new_budget as isize).wrapping_sub(current_budget as isize);
                            (FeedbackVector::invocation_count_before_stable_with_relaxed_load_tag(
                                vector.arrow(),
                                RELAXED_LOAD,
                            ) as i32)
                                .wrapping_add(saturated_cast::<
                                    i32,
                                    f64,
                                    { SATURATE_FAST_OP_IS_SUPPORTED },
                                    SaturateFastOpF64<i32>,
                                    DstRangeRelationToSrcRangeImpl<i32, f64>,
                                >(rt::math::ceil(
                                    new_consumed_budget as f64 / bytecodes as f64,
                                )))
                        } else {
                            // Initial interrupt budget is
                            // v8_flags.invocation_count_for{maglev|turbofan} * bytecodes
                            let total_consumed_budget = ((*if is_maglev_enabled() {
                                &raw mut (*V8_FLAGS.p()).invocation_count_for_maglev
                            } else {
                                &raw mut (*V8_FLAGS.p()).invocation_count_for_turbofan
                            })
                            .to_value() as isize)
                                .wrapping_mul(bytecodes as isize)
                                .wrapping_sub(current_budget as isize);
                            saturated_cast::<
                                i32,
                                f64,
                                { SATURATE_FAST_OP_IS_SUPPORTED },
                                SaturateFastOpF64<i32>,
                                DstRangeRelationToSrcRangeImpl<i32, f64>,
                            >(rt::math::ceil(
                                total_consumed_budget as f64 / bytecodes as f64,
                            ))
                        };
                    if new_invocation_count_before_stable >= V8_FLAGS.invocation_count_for_early_optimization.to_value()
                    {
                        FeedbackVector::set_invocation_count_before_stable(
                            vector.arrow(),
                            V8_FLAGS.invocation_count_for_early_optimization.to_value() as u8,
                            RELAXED_STORE,
                        );
                        SharedFunctionInfo::set_cached_tiering_decision(shared.arrow(), CachedTieringDecision::Normal);
                    } else {
                        FeedbackVector::set_invocation_count_before_stable(
                            vector.arrow(),
                            new_invocation_count_before_stable as u8,
                            RELAXED_STORE,
                        );
                    }
                } else {
                    SharedFunctionInfo::set_cached_tiering_decision(shared.arrow(), CachedTieringDecision::Normal);
                }
            }
            if !V8_FLAGS.profile_guided_optimization.to_value()
                || should_reset_interrupt_budget_by_ic_change(SharedFunctionInfo::cached_tiering_decision(
                    shared.arrow(),
                ))
            {
                if new_budget > current_budget {
                    if V8_FLAGS.trace_opt_verbose.to_value() {
                        printf(
                            c"[delaying optimization of %s, IC changed]\n".as_ptr(),
                            rt::va!(rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow())).0.get()),
                        );
                    }
                    FeedbackVector::set_interrupt_budget_reset_by_ic_change(vector.arrow(), true);
                    FeedbackCell::set_interrupt_budget(cell.arrow(), new_budget);
                }
            }
        }
    }
}

impl OnInterruptTickScope {
    pub unsafe fn construct(this: *mut Self) { _ = DisallowGarbageCollection::new(); }
}

impl TieringManager {
    pub unsafe fn on_interrupt_tick(this: *mut Self, function: DirectHandle<JSFunction>, code_kind: CodeKind) {
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            (*this).isolate,
        );
        // Remember whether the function had a vector at this point. This is
        // relevant later since the configuration 'Ignition without a vector' can be
        // considered a tier on its own. We begin tiering up to tiers higher than
        // Sparkplug only when reaching this point *with* a feedback vector.
        let had_feedback_vector = JSFunction::has_feedback_vector(function.arrow().arrow().arrow());
        let first_time_tiered_up_to_sparkplug = first_time_tier_up_to_sparkplug((*this).isolate, function.deref());
        // We don't want to trigger GC in the middle of OSR, so do not build a
        // baseline code for such case.
        let maybe_had_optimized_osr_code = had_feedback_vector
            && FeedbackVector::maybe_has_optimized_osr_code(
                JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow(),
            );
        let compile_sparkplug =
            can_compile_with_baseline((*this).isolate, JSFunction::shared(function.arrow().arrow().arrow()))
                && JSFunction::active_tier_is_ignition(
                    function.arrow().arrow().arrow(),
                    IsolateForSandbox::new((*this).isolate),
                )
                && !maybe_had_optimized_osr_code;
        // Ensure that the feedback vector has been allocated.
        if !had_feedback_vector {
            if compile_sparkplug
                && matches!(
                    SharedFunctionInfo::cached_tiering_decision(
                        JSFunction::shared(function.arrow().arrow().arrow()).arrow()
                    ),
                    CachedTieringDecision::Pending
                )
            {
                // Mark the function as compiled with sparkplug before the feedback
                // vector is created to initialize the interrupt budget for the next
                // tier.
                SharedFunctionInfo::set_cached_tiering_decision(
                    JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                    CachedTieringDecision::EarlySparkplug,
                );
            }
            JSFunction::create_and_attach_feedback_vector((*this).isolate, function, &raw mut is_compiled_scope);
            rt::dcheck!(is_compiled_scope.is_compiled());
            // Also initialize the invocation count here. This is only really needed
            // for OSR. When we OSR functions with lazy feedback allocation we want to
            // have a non zero invocation count so we can inline functions.
            FeedbackVector::set_invocation_count(
                JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow(),
                1,
                RELAXED_STORE,
            );
        }
        // DCHECK(function->has_feedback_vector());
        // DCHECK(function->shared()->is_compiled());
        // DCHECK(function->shared()->has_bytecode_array());
        // TODO(jgruber): Consider integrating this into a linear tiering system
        // controlled by TieringState in which the order is always
        // Ignition-Sparkplug-Turbofan, and only a single tierup is requested at
        // once.
        // It's unclear whether this is possible and/or makes sense - for example,
        // batching compilation can introduce arbitrary latency between the SP
        // compile request and fulfillment, which doesn't work with strictly linear
        // tiering.
        if compile_sparkplug {
            if V8_FLAGS.baseline_batch_compilation.to_value() {
                BaselineBatchCompiler::enqueue_function(Isolate::baseline_batch_compiler((*this).isolate), function);
            } else {
                let mut inner_is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                    JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                    (*this).isolate,
                );
                Compiler::compile_baseline(
                    (*this).isolate,
                    function,
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    &raw mut inner_is_compiled_scope,
                );
            }
        }
        // We only tier up beyond sparkplug if we already had a feedback vector.
        if first_time_tiered_up_to_sparkplug {
            // If we didn't have a feedback vector, the interrupt budget has already
            // been set by JSFunction::create_and_attach_feedback_vector, so no need to
            // set it again.
            if had_feedback_vector {
                if matches!(
                    SharedFunctionInfo::cached_tiering_decision(
                        JSFunction::shared(function.arrow().arrow().arrow()).arrow()
                    ),
                    CachedTieringDecision::Pending
                ) {
                    SharedFunctionInfo::set_cached_tiering_decision(
                        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                        CachedTieringDecision::EarlySparkplug,
                    );
                }
                JSFunction::set_interrupt_budget(
                    function.arrow().arrow().arrow(),
                    (*this).isolate,
                    BudgetModification::Raise,
                    optional::<CodeKind>::new_code_kind(),
                );
            }
            return;
        }
        // Don't tier up if Turbofan is disabled.
        // TODO(jgruber): Update this for a multi-tier world.
        if !Isolate::use_optimizer((*this).isolate) {
            JSFunction::set_interrupt_budget(
                function.arrow().arrow().arrow(),
                (*this).isolate,
                BudgetModification::Raise,
                optional::<CodeKind>::new_code_kind(),
            );
            return;
        }
        // --- We've decided to proceed for now. ---

        rt::local!(scope = OnInterruptTickScope::construct());
        let function_obj = function.deref();
        Self::maybe_optimize_frame(this, function_obj, code_kind);
        // Make sure to set the interrupt budget after maybe starting an optimization,
        // so that the interrupt budget size takes into account tiering state.
        rt::dcheck!(had_feedback_vector);
        JSFunction::set_interrupt_budget(
            function.arrow().arrow().arrow(),
            (*this).isolate,
            BudgetModification::Raise,
            optional::<CodeKind>::new_code_kind(),
        );
    }
}
