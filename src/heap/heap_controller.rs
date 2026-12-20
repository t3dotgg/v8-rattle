// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-controller.cc, src/heap/heap-controller.h

use crate::include::v8_internal::{KB, MB};
use crate::include::v8_isolate::ResourceConstraints;
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__algorithm::min::min_usize;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, __atomic_base_usize_0, atomic_bool, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::{CmpGEImpl_usize_usize, V8_Fatal};
use crate::src::base::numerics::safe_conversions::saturated_cast_usize_eab3;
use crate::src::common::globals::{HeapGrowingMode, heap_growing_mode};
use crate::src::copies::base::logging::CmpLTImpl_i32_usize;
use crate::src::copies::lib::__optional::optional::optional_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{Heap, Heap_LimitsComputationResult};

pub unsafe fn MaximumGlobalMemorySizeFromV8Size(v8_limit: usize) -> usize {
    saturated_cast_usize_eab3(v8_limit.wrapping_mul((*v8_flags.p()).maximum_global_heap_limit_factor.to_i32() as usize))
}

pub unsafe fn SqrtAllocationLimitFactorFromGrowingMode(growing_mode: HeapGrowingMode) -> f64 {
    match growing_mode {
        heap_growing_mode::kConservative | heap_growing_mode::kMinimal => {
            return (*v8_flags.p()).sqrt_allocation_limits_minimal_factor.to_i32() as f64;
        }
        heap_growing_mode::kSlow => return (*v8_flags.p()).sqrt_allocation_limits_slow_factor.to_i32() as f64,
        heap_growing_mode::kDefault => return (*v8_flags.p()).sqrt_allocation_limits_factor.to_i32() as f64,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl MemoryController_GlobalMemoryTrait {
    pub unsafe fn ComputeSqrtLimit(
        heap_size_at_last_gc: usize,
        allocation_speed: f64,
        total_size_of_objects: usize,
        limit_factor: f64,
    ) -> usize {
        // Sqrt heap limit based on https://arxiv.org/abs/2204.10455.
        // The original formula is `M = L + sqrt(Lg/cs)`
        // M: Computed Heap limit
        // L: Live memory, generally assumed to be memory after the last GC
        // g: Allocation speed
        // s: GC speed
        // c: Control parameter (lagrange multiplier)
        // For simplicity, we assume a constant GC speed, and replace sqrt(1/cs)
        // by `limit_factor`. We also assume that GC cost (L/s) is proportional to
        // `total_size_excluding_external_at_last_gc_`, which includes young
        // objects and excludes external memory, for both old gen or global limit.
        let computed_limit: f64 = heap_size_at_last_gc as f64
            + limit_factor * rt::math::sqrt(allocation_speed * total_size_of_objects as f64);
        let min_limit: f64 =
            (*v8_flags.p()).sqrt_allocation_limits_min_growing_factor.to_f64() * heap_size_at_last_gc as f64;
        let max_limit: f64 =
            (*v8_flags.p()).sqrt_allocation_limits_max_growing_factor.to_f64() * heap_size_at_last_gc as f64;
        rt::f64_to_usize(rt::clamp(computed_limit, min_limit, max_limit))
    }
}

impl MemoryController_V8HeapTrait {
    pub unsafe fn ComputeSqrtLimit(
        heap_size_at_last_gc: usize,
        allocation_speed: f64,
        total_size_of_objects: usize,
        limit_factor: f64,
    ) -> usize {
        // Sqrt heap limit based on https://arxiv.org/abs/2204.10455.
        // The original formula is `M = L + sqrt(Lg/cs)`
        // M: Computed Heap limit
        // L: Live memory, generally assumed to be memory after the last GC
        // g: Allocation speed
        // s: GC speed
        // c: Control parameter (lagrange multiplier)
        // For simplicity, we assume a constant GC speed, and replace sqrt(1/cs)
        // by `limit_factor`. We also assume that GC cost (L/s) is proportional to
        // `total_size_excluding_external_at_last_gc_`, which includes young
        // objects and excludes external memory, for both old gen or global limit.
        let computed_limit: f64 = heap_size_at_last_gc as f64
            + limit_factor * rt::math::sqrt(allocation_speed * total_size_of_objects as f64);
        let min_limit: f64 =
            (*v8_flags.p()).sqrt_allocation_limits_min_growing_factor.to_f64() * heap_size_at_last_gc as f64;
        let max_limit: f64 =
            (*v8_flags.p()).sqrt_allocation_limits_max_growing_factor.to_f64() * heap_size_at_last_gc as f64;
        rt::f64_to_usize(rt::clamp(computed_limit, min_limit, max_limit))
    }
}

impl MemoryController_GlobalMemoryTrait {
    pub unsafe fn GrowingFactor(
        isolate: *mut Isolate,
        physical_memory: usize,
        max_heap_size: usize,
        gc_speed: optional_f64,
        mutator_speed: f64,
        growing_mode: HeapGrowingMode,
    ) -> f64 {
        let max_factor = Self::MaxGrowingFactor(physical_memory, max_heap_size);
        let mut factor = Self::DynamicGrowingFactor(gc_speed, mutator_speed, max_factor);
        match growing_mode {
            heap_growing_mode::kConservative | heap_growing_mode::kSlow => {
                factor = rt::min(factor, BaseControllerTrait::kConservativeGrowingFactor);
            }
            heap_growing_mode::kMinimal => {
                factor = BaseControllerTrait::kMinGrowingFactor;
            }
            heap_growing_mode::kDefault => {}
            _ => {}
        }
        if (*v8_flags.p()).heap_growing_percent.to_i32() > 0 {
            factor = 1.0 + (*v8_flags.p()).heap_growing_percent.to_i32() as f64 / 100.0;
        }
        if (*v8_flags.p()).trace_gc_verbose.to_bool() {
            Isolate::PrintWithTimestamp(
                isolate,
                c"[%s] factor %.1f based on mu=%.3f, speed_ratio=%.f (gc=%.f, mutator=%.f)\n".as_ptr(),
                rt::va!(
                    GlobalMemoryTrait_kName.p() as *const i8,
                    factor,
                    BaseControllerTrait::kTargetMutatorUtilization,
                    optional_f64::value_or_i32_const(&raw const gc_speed, &mut 0) / mutator_speed,
                    optional_f64::value_or_i32_const(&raw const gc_speed, &mut 0),
                    mutator_speed
                ),
            );
        }
        factor
    }
}

impl MemoryController_V8HeapTrait {
    pub unsafe fn GrowingFactor(
        isolate: *mut Isolate,
        physical_memory: usize,
        max_heap_size: usize,
        gc_speed: optional_f64,
        mutator_speed: f64,
        growing_mode: HeapGrowingMode,
    ) -> f64 {
        let max_factor = Self::MaxGrowingFactor(physical_memory, max_heap_size);
        let mut factor = Self::DynamicGrowingFactor(gc_speed, mutator_speed, max_factor);
        match growing_mode {
            heap_growing_mode::kConservative | heap_growing_mode::kSlow => {
                factor = rt::min(factor, BaseControllerTrait::kConservativeGrowingFactor);
            }
            heap_growing_mode::kMinimal => {
                factor = BaseControllerTrait::kMinGrowingFactor;
            }
            heap_growing_mode::kDefault => {}
            _ => {}
        }
        if (*v8_flags.p()).heap_growing_percent.to_i32() > 0 {
            factor = 1.0 + (*v8_flags.p()).heap_growing_percent.to_i32() as f64 / 100.0;
        }
        if (*v8_flags.p()).trace_gc_verbose.to_bool() {
            Isolate::PrintWithTimestamp(
                isolate,
                c"[%s] factor %.1f based on mu=%.3f, speed_ratio=%.f (gc=%.f, mutator=%.f)\n".as_ptr(),
                rt::va!(
                    V8HeapTrait_kName.p() as *const i8,
                    factor,
                    BaseControllerTrait::kTargetMutatorUtilization,
                    optional_f64::value_or_i32_const(&raw const gc_speed, &mut 0) / mutator_speed,
                    optional_f64::value_or_i32_const(&raw const gc_speed, &mut 0),
                    mutator_speed
                ),
            );
        }
        factor
    }
}

impl MemoryController_GlobalMemoryTrait {
    pub unsafe fn MaxGrowingFactor(physical_memory: usize, max_heap_size: usize) -> f64 {
        let kMinSmallFactor: f64 = 1.3;
        let kMaxSmallFactor: f64 = 2.0;
        let kHighFactor: f64 = 4.0;
        let max_heap_size_threshold: usize =
            1024usize.wrapping_mul(Heap::HeapLimitMultiplier(physical_memory)).wrapping_mul(MB as usize);
        // If we are on a device with lots of memory, we allow a high heap
        // growing factor.
        if max_heap_size >= max_heap_size_threshold {
            return kHighFactor;
        }
        let max_size: usize = max_heap_size.max(Heap::kDefaultMinHeapSize);
        // On smaller devices we linearly scale the factor: C+(D-C)*(X-A)/(B-A)
        let factor: f64 = kMinSmallFactor
            + (kMaxSmallFactor - kMinSmallFactor) * max_size.wrapping_sub(Heap::kDefaultMinHeapSize) as f64
                / max_heap_size_threshold.wrapping_sub(Heap::kDefaultMinHeapSize) as f64;
        factor
    }
}

impl MemoryController_V8HeapTrait {
    pub unsafe fn MaxGrowingFactor(physical_memory: usize, max_heap_size: usize) -> f64 {
        let kMinSmallFactor: f64 = 1.3;
        let kMaxSmallFactor: f64 = 2.0;
        let kHighFactor: f64 = 4.0;
        let max_heap_size_threshold: usize =
            1024usize.wrapping_mul(Heap::HeapLimitMultiplier(physical_memory)).wrapping_mul(MB as usize);
        // If we are on a device with lots of memory, we allow a high heap
        // growing factor.
        if max_heap_size >= max_heap_size_threshold {
            return kHighFactor;
        }
        let max_size: usize = max_heap_size.max(Heap::kDefaultMinHeapSize);
        // On smaller devices we linearly scale the factor: C+(D-C)*(X-A)/(B-A)
        let factor: f64 = kMinSmallFactor
            + (kMaxSmallFactor - kMinSmallFactor) * max_size.wrapping_sub(Heap::kDefaultMinHeapSize) as f64
                / max_heap_size_threshold.wrapping_sub(Heap::kDefaultMinHeapSize) as f64;
        factor
    }
}

impl MemoryController_GlobalMemoryTrait {
    // Given GC speed in bytes per ms, the allocation throughput in bytes per ms
    // (mutator speed), this function returns the heap growing factor that will
    // achieve the target_mutator_utilization_ if the GC speed and the mutator speed
    // remain the same until the next GC.
    //
    // For a fixed time-frame T = TM + TG, the mutator utilization is the ratio
    // TM / (TM + TG), where TM is the time spent in the mutator and TG is the
    // time spent in the garbage collector.
    //
    // Let MU be target_mutator_utilization_, the desired mutator utilization for
    // the time-frame from the end of the current GC to the end of the next GC.
    // Based on the MU we can compute the heap growing factor F as
    //
    // F = R * (1 - MU) / (R * (1 - MU) - MU), where R = gc_speed / mutator_speed.
    //
    // This formula can be derived as follows.
    //
    // F = Limit / Live by definition, where the Limit is the allocation limit,
    // and the Live is size of live objects.
    // Let’s assume that we already know the Limit. Then:
    //   TG = Limit / gc_speed
    //   TM = (TM + TG) * MU, by definition of MU.
    //   TM = TG * MU / (1 - MU)
    //   TM = Limit *  MU / (gc_speed * (1 - MU))
    // On the other hand, if the allocation throughput remains constant:
    //   Limit = Live + TM * allocation_throughput = Live + TM * mutator_speed
    // Solving it for TM, we get
    //   TM = (Limit - Live) / mutator_speed
    // Combining the two equation for TM:
    //   (Limit - Live) / mutator_speed = Limit * MU / (gc_speed * (1 - MU))
    //   (Limit - Live) = Limit * MU * mutator_speed / (gc_speed * (1 - MU))
    // substitute R = gc_speed / mutator_speed
    //   (Limit - Live) = Limit * MU  / (R * (1 - MU))
    // substitute F = Limit / Live
    //   F - 1 = F * MU  / (R * (1 - MU))
    //   F - F * MU / (R * (1 - MU)) = 1
    //   F * (1 - MU / (R * (1 - MU))) = 1
    //   F * (R * (1 - MU) - MU) / (R * (1 - MU)) = 1
    //   F = R * (1 - MU) / (R * (1 - MU) - MU)
    pub unsafe fn DynamicGrowingFactor(mut gc_speed: optional_f64, mutator_speed: f64, max_factor: f64) -> f64 {
        if !gc_speed.to_bool() || mutator_speed == 0.0 {
            return max_factor;
        }
        let speed_ratio: f64 = *optional_f64::__Cr_op_deref_d173e(&raw mut gc_speed) / mutator_speed;
        let a: f64 = speed_ratio * (1.0 - BaseControllerTrait::kTargetMutatorUtilization);
        let b: f64 = speed_ratio * (1.0 - BaseControllerTrait::kTargetMutatorUtilization)
            - BaseControllerTrait::kTargetMutatorUtilization;
        // The factor is a / b, but we need to check for small b first.
        let mut factor: f64 = if a < b * max_factor { a / b } else { max_factor };
        factor = rt::max(factor, BaseControllerTrait::kMinGrowingFactor);
        factor
    }
}

impl MemoryController_V8HeapTrait {
    pub unsafe fn DynamicGrowingFactor(mut gc_speed: optional_f64, mutator_speed: f64, max_factor: f64) -> f64 {
        if !gc_speed.to_bool() || mutator_speed == 0.0 {
            return max_factor;
        }
        let speed_ratio: f64 = *optional_f64::__Cr_op_deref_d173e(&raw mut gc_speed) / mutator_speed;
        let a: f64 = speed_ratio * (1.0 - BaseControllerTrait::kTargetMutatorUtilization);
        let b: f64 = speed_ratio * (1.0 - BaseControllerTrait::kTargetMutatorUtilization)
            - BaseControllerTrait::kTargetMutatorUtilization;
        // The factor is a / b, but we need to check for small b first.
        let mut factor: f64 = if a < b * max_factor { a / b } else { max_factor };
        factor = rt::max(factor, BaseControllerTrait::kMinGrowingFactor);
        factor
    }
}

impl V8HeapTrait {
    pub unsafe fn BoundAllocationLimit(
        current_size: usize,
        mut limit: usize,
        min_size: usize,
        max_size: usize,
        new_space_capacity: usize,
    ) -> usize {
        let _cmp = CmpLTImpl_i32_usize(0, current_size);
        rt::check!(_cmp, V8_Fatal, c"0 < current_size");
        limit = limit
            .max(current_size.wrapping_add(Self::kMinimumAllocationLimitGrowingStep))
            .wrapping_add(new_space_capacity);
        let halfway_to_the_max: usize = current_size.wrapping_add(max_size) / 2;
        saturated_cast_usize_eab3(rt::clamp(limit, min_size, halfway_to_the_max))
    }
}

impl GlobalMemoryTrait {
    pub unsafe fn BoundAllocationLimit(
        current_size: usize,
        mut limit: usize,
        min_size: usize,
        max_size: usize,
        new_space_capacity: usize,
    ) -> usize {
        let _cmp = CmpLTImpl_i32_usize(0, current_size);
        rt::check!(_cmp, V8_Fatal, c"0 < current_size");
        limit = limit
            .max(current_size.wrapping_add(Self::kMinimumAllocationLimitGrowingStep))
            .wrapping_add(new_space_capacity);
        let halfway_to_the_max: usize = current_size.wrapping_add(max_size) / 2;
        let result: usize = rt::clamp(limit, min_size, halfway_to_the_max);
        saturated_cast_usize_eab3(result.max(current_size.wrapping_add(Self::kMinimumAllocationLimitGrowingStep)))
    }
}

impl HeapLimits {
    pub unsafe fn GlobalMemorySizeFromV8Size(v8_size: usize) -> usize {
        let kGlobalMemoryToV8Ratio: usize = 2;
        usize::MAX.min(v8_size.wrapping_mul(kGlobalMemoryToV8Ratio))
    }

    pub unsafe fn AtLeastCurrentLimits(this: *const Self) -> HeapLimitBounds {
        HeapLimitBounds {
            minimum_old_generation_allocation_limit: Self::old_generation_allocation_limit(this),
            maximum_old_generation_allocation_limit: usize::MAX,
            minimum_global_allocation_limit: Self::global_allocation_limit(this),
            maximum_global_allocation_limit: usize::MAX,
        }
    }

    pub unsafe fn AtMostCurrentLimits(this: *const Self) -> HeapLimitBounds {
        HeapLimitBounds {
            minimum_old_generation_allocation_limit: 0,
            maximum_old_generation_allocation_limit: Self::old_generation_allocation_limit(this),
            minimum_global_allocation_limit: 0,
            maximum_global_allocation_limit: Self::global_allocation_limit(this),
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        constraints: *const ResourceConstraints,
        max_old_generation_size: usize,
        initial_old_generation_size: usize,
    ) {
        (*this).heap_ = heap;
        (*this).initial_max_old_generation_size_ = 0;
        (*this).initial_old_generation_size_ = 0;
        (*this).using_initial_limit_ = atomic_bool::new_bool(true);
        (*this).min_old_generation_size_ = 0;
        (*this).max_old_generation_size_ = atomic_usize::new_usize(0);
        (*this).min_global_memory_size_ = 0;
        (*this).max_global_memory_size_ = atomic_usize::new_usize(0);
        (*this).old_generation_size_at_last_gc_ = 0;
        (*this).old_generation_wasted_at_last_gc_ = 0;
        (*this).embedder_size_at_last_gc_ = 0;
        (*this).total_size_excluding_external_at_last_gc_ = 0;
        (*this).external_memory_low_since_last_gc_ = atomic_usize::new_usize(0);
        (*this).external_memory_limit_for_interrupt_ =
            atomic_usize::new_usize(Self::kExternalAllocationLimitForInterrupt);
        (*this).old_generation_allocation_limit_ = atomic_usize::new_usize(0);
        (*this).global_allocation_limit_ = atomic_usize::new_usize(0);
        (*this).initial_old_generation_size_ = initial_old_generation_size;
        (*this).initial_max_old_generation_size_ = max_old_generation_size;
        Self::SetMaximumSizes(
            this,
            max_old_generation_size,
            ResourceConstraints::physical_memory_size_in_bytes(constraints),
        );
        Self::ResetAllocationLimit(this);
    }

    pub unsafe fn UpdateAllocationLimits(
        this: *mut Self,
        mode: HeapGrowingMode,
        boundaries: *const HeapLimitBounds,
        caller: *const i8,
    ) -> Heap_LimitsComputationResult {
        GCTracer::RecordGCSizeCounters(Self::tracer(this));
        let v8_gc_speed = GCTracer::OldGenerationSpeedInBytesPerMillisecond(Self::tracer(this));
        let v8_mutator_speed = GCTracer::OldGenerationAllocationThroughputInBytesPerMillisecond(Self::tracer(this));
        let v8_growing_factor = MemoryController_V8HeapTrait::GrowingFactor(
            Self::isolate(this),
            Heap::physical_memory((*this).heap_),
            Self::max_old_generation_size(this),
            v8_gc_speed,
            v8_mutator_speed,
            mode,
        );
        let embedder_gc_speed = GCTracer::EmbedderSpeedInBytesPerMillisecond(Self::tracer(this));
        let embedder_speed = GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(Self::tracer(this));
        let embedder_growing_factor: f64 =
            if embedder_gc_speed.base.base.base.base.base.has_value() && embedder_speed > 0.0 {
                MemoryController_GlobalMemoryTrait::GrowingFactor(
                    Self::isolate(this),
                    Heap::physical_memory((*this).heap_),
                    Self::max_global_memory_size(this),
                    embedder_gc_speed,
                    embedder_speed,
                    mode,
                )
            } else {
                BaseControllerTrait::kMinGrowingFactor
            };
        let new_space_capacity = Heap::NewSpaceTargetCapacity((*this).heap_);
        let old_gen_consumed_bytes_at_last_gc = Self::OldGenerationConsumedBytesAtLastGC(this);
        let global_growing_factor: f64 = rt::max(v8_growing_factor, embedder_growing_factor);
        let external_growing_factor: f64 =
            rt::min(global_growing_factor, (*v8_flags.p()).external_memory_max_growing_factor.value());
        let global_consumed_bytes_at_last_gc = Self::GlobalConsumedBytesAtLastGC(this);
        let mut computed_old_generation_allocation_limit: usize = 0;
        let mut computed_global_allocation_limit: usize = 0;
        if (*v8_flags.p()).sqrt_allocation_limits.to_bool() {
            let limit_factor = SqrtAllocationLimitFactorFromGrowingMode(mode);
            computed_old_generation_allocation_limit = MemoryController_V8HeapTrait::ComputeSqrtLimit(
                old_gen_consumed_bytes_at_last_gc,
                v8_mutator_speed,
                (*this).total_size_excluding_external_at_last_gc_,
                limit_factor,
            );
            let global_mutator_speed: f64 = v8_mutator_speed
                + embedder_speed
                + GCTracer::ExternalAllocationThroughputInBytesPerMillisecond(Self::tracer(this));
            computed_global_allocation_limit = MemoryController_GlobalMemoryTrait::ComputeSqrtLimit(
                global_consumed_bytes_at_last_gc,
                global_mutator_speed,
                (*this).total_size_excluding_external_at_last_gc_,
                limit_factor,
            );
        } else {
            computed_old_generation_allocation_limit =
                rt::f64_to_usize(old_gen_consumed_bytes_at_last_gc as f64 * v8_growing_factor);
            let global_consumed_bytes_baseline: usize =
                old_gen_consumed_bytes_at_last_gc.wrapping_add((*this).embedder_size_at_last_gc_);
            computed_global_allocation_limit = rt::f64_to_usize(
                global_consumed_bytes_baseline as f64 * global_growing_factor
                    + Self::external_memory_low_since_last_gc(this) as f64 * external_growing_factor,
            );
        }
        let preliminary_old_generation_allocation_limit = V8HeapTrait::BoundAllocationLimit(
            old_gen_consumed_bytes_at_last_gc,
            computed_old_generation_allocation_limit,
            (*this).min_old_generation_size_,
            Self::max_old_generation_size(this),
            new_space_capacity,
        );
        let preliminary_global_allocation_limit = GlobalMemoryTrait::BoundAllocationLimit(
            global_consumed_bytes_at_last_gc,
            computed_global_allocation_limit,
            (*this).min_global_memory_size_,
            Self::max_global_memory_size(this),
            new_space_capacity,
        );
        // Now enforce provided boundaries on computed/preliminary limits.
        let next_old_generation_allocation_limit = HeapLimitBounds::bounded_old_generation_allocation_limit(
            boundaries,
            preliminary_old_generation_allocation_limit,
        );
        let next_global_allocation_limit =
            HeapLimitBounds::bounded_global_allocation_limit(boundaries, preliminary_global_allocation_limit);
        let _cmp = CmpGEImpl_usize_usize(next_global_allocation_limit, next_old_generation_allocation_limit);
        rt::check!(_cmp, V8_Fatal, c"next_global_allocation_limit >= next_old_generation_allocation_limit");
        Self::SetAllocationLimit(
            this,
            next_old_generation_allocation_limit,
            next_global_allocation_limit,
            c"UpdateAllocationLimits".as_ptr(),
        );
        Heap_LimitsComputationResult {
            old_generation_allocation_limit: next_old_generation_allocation_limit,
            global_allocation_limit: next_global_allocation_limit,
        }
    }

    // When old generation allocation limit is not configured (before the first full
    // GC), this method shrinks the initial very large old generation size. This
    // method can only shrink allocation limits but not increase it again.
    pub unsafe fn ShrinkAllocationLimitIfNotConfigured(
        this: *mut Self,
        old_generation_consumed: usize,
        global_consumed: usize,
    ) {
        if !Self::using_initial_limit(this) {
            return;
        }
        let mut new_old_generation_allocation_limit: usize = old_generation_consumed
            .wrapping_add(V8HeapTrait::kMinimumAllocationLimitGrowingStep)
            .max(rt::f64_to_usize(
                Self::old_generation_allocation_limit(this) as f64
                    * (GCTracer::AverageSurvivalRatio(Self::tracer(this)) / 1e02),
            ));
        new_old_generation_allocation_limit =
            new_old_generation_allocation_limit.min(Self::old_generation_allocation_limit(this));
        let mut new_global_allocation_limit: usize =
            global_consumed.wrapping_add(GlobalMemoryTrait::kMinimumAllocationLimitGrowingStep).max(rt::f64_to_usize(
                Self::global_allocation_limit(this) as f64
                    * (GCTracer::AverageSurvivalRatio(Self::tracer(this)) / 1e02),
            ));
        new_global_allocation_limit = new_global_allocation_limit.min(Self::global_allocation_limit(this));
        Self::SetAllocationLimit(
            this,
            new_old_generation_allocation_limit,
            new_global_allocation_limit,
            c"ShrinkAllocationLimitIfNotConfigured".as_ptr(),
        );
    }

    pub unsafe fn SetAllocationLimit(
        this: *mut Self,
        new_old_generation_allocation_limit: usize,
        new_global_allocation_limit: usize,
        reason: *const i8,
    ) {
        let _cmp = CmpGEImpl_usize_usize(new_global_allocation_limit, new_old_generation_allocation_limit);
        rt::check!(_cmp, V8_Fatal, c"new_global_allocation_limit >= new_old_generation_allocation_limit");
        __atomic_base_usize_0::store(
            &raw mut (*this).old_generation_allocation_limit_.base.base,
            new_old_generation_allocation_limit,
            memory_order_relaxed,
        );
        __atomic_base_usize_0::store(
            &raw mut (*this).global_allocation_limit_.base.base,
            new_global_allocation_limit,
            memory_order_relaxed,
        );
    }

    pub unsafe fn ResetAllocationLimit(this: *mut Self) {
        Self::SetAllocationLimit(
            this,
            (*this).initial_old_generation_size_,
            Self::GlobalMemorySizeFromV8Size((*this).initial_old_generation_size_),
            c"ResetAllocationLimit".as_ptr(),
        );
        Self::set_using_initial_limit(this, true);
    }

    pub unsafe fn SetMaximumSizes(this: *mut Self, max_old_generation_size: usize, physical_memory: usize) {
        __atomic_base_usize_0::store(
            &raw mut (*this).max_old_generation_size_.base.base,
            max_old_generation_size,
            memory_order_relaxed,
        );
        __atomic_base_usize_0::store(
            &raw mut (*this).max_global_memory_size_.base.base,
            if (*v8_flags.p()).enforce_global_heap_limit.to_bool() {
                MaximumGlobalMemorySizeFromV8Size(max_old_generation_size)
            } else {
                Self::GlobalMemorySizeFromV8Size(max_old_generation_size)
            },
            memory_order_relaxed,
        );
    }

    pub unsafe fn MaybeResetMaximumSizes(this: *mut Self, physical_memory: usize) {
        if (*this).initial_max_old_generation_size_ < Self::max_old_generation_size(this) {
            Self::SetMaximumSizes(this, (*this).initial_max_old_generation_size_, physical_memory);
        }
    }

    pub unsafe fn SetMinimumSizes(this: *mut Self, min_old_generation_size: usize, physical_memory: usize) {
        (*this).min_old_generation_size_ = min_old_generation_size;
        (*this).min_global_memory_size_ = Self::GlobalMemorySizeFromV8Size((*this).min_old_generation_size_);
    }

    pub unsafe fn UpdateConsumedAfterGC(this: *mut Self) {
        (*this).old_generation_size_at_last_gc_ = Heap::OldGenerationSizeOfObjects((*this).heap_);
        (*this).old_generation_wasted_at_last_gc_ = Heap::OldGenerationWastedBytes((*this).heap_);
        (*this).embedder_size_at_last_gc_ = Heap::EmbedderSizeOfObjects((*this).heap_);
        (*this).total_size_excluding_external_at_last_gc_ =
            Heap::SizeOfObjects((*this).heap_).wrapping_add(Heap::EmbedderSizeOfObjects((*this).heap_));
        // The GC may call `UpdateLowSinceMarkCompact` even when
        // `is_external_memory_limit_updates_suspended_` is true.
        let external_memory_total = Heap::external_memory((*this).heap_);
        Self::UpdateExternalMemoryLowSinceLastGC(this, external_memory_total);
        // Limits can now be computed based on estimate from MARK_COMPACT.
        Self::set_using_initial_limit(this, false);
    }

    pub unsafe fn UpdateExternalMemoryLowSinceLastGC(this: *mut Self, value: usize) {
        __atomic_base_usize_0::store(
            &raw mut (*this).external_memory_low_since_last_gc_.base.base,
            value,
            memory_order_relaxed,
        );
        Self::UpdateExternalMemoryLimitForInterrupt(this, value);
    }

    pub unsafe fn UpdateExternalMemoryLimitForInterrupt(this: *mut Self, amount: usize) {
        __atomic_base_usize_0::store(
            &raw mut (*this).external_memory_limit_for_interrupt_.base.base,
            amount.wrapping_add(Self::kExternalAllocationLimitForInterrupt),
            memory_order_relaxed,
        );
    }

    pub unsafe fn OldGenerationConsumedBytesAtLastGC(this: *const Self) -> usize {
        (*this).old_generation_size_at_last_gc_.wrapping_add((*this).old_generation_wasted_at_last_gc_)
    }

    pub unsafe fn GlobalConsumedBytesAtLastGC(this: *const Self) -> usize {
        Self::OldGenerationConsumedBytesAtLastGC(this)
            .wrapping_add((*this).embedder_size_at_last_gc_)
            .wrapping_add(Self::external_memory_low_since_last_gc(this))
    }

    pub unsafe fn PromotedSinceLastGC(this: *const Self, old_generation_size: usize) -> usize {
        if old_generation_size > (*this).old_generation_size_at_last_gc_ {
            old_generation_size.wrapping_sub((*this).old_generation_size_at_last_gc_)
        } else {
            0
        }
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseControllerTrait {
    pub _empty: u8,
}

impl BaseControllerTrait {
    pub const kMinGrowingFactor: f64 = 1.1;

    pub const kMaxGrowingFactor: f64 = 4.0;

    pub const kConservativeGrowingFactor: f64 = 1.3;

    pub const kTargetMutatorUtilization: f64 = 0.97;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapTrait {
    pub _empty: u8,
}

pub static V8HeapTrait_kName: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"HeapController"));

impl V8HeapTrait {
    pub const kMinimumAllocationLimitGrowingStep: usize = (8 * MB) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalMemoryTrait {
    pub _empty: u8,
}

pub static GlobalMemoryTrait_kName: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"GlobalMemoryController"));

impl GlobalMemoryTrait {
    pub const kMinimumAllocationLimitGrowingStep: usize = (8 * MB) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryController_GlobalMemoryTrait {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryController_V8HeapTrait {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLimitBounds {
    pub minimum_old_generation_allocation_limit: usize,
    pub maximum_old_generation_allocation_limit: usize,
    pub minimum_global_allocation_limit: usize,
    pub maximum_global_allocation_limit: usize,
}

impl HeapLimitBounds {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            minimum_old_generation_allocation_limit: 0,
            maximum_old_generation_allocation_limit: usize::MAX,
            minimum_global_allocation_limit: 0,
            maximum_global_allocation_limit: usize::MAX,
        }
    }

    #[inline]
    pub unsafe fn bounded_old_generation_allocation_limit(this: *const Self, val: usize) -> usize {
        rt::clamp(val, (*this).minimum_old_generation_allocation_limit, (*this).maximum_old_generation_allocation_limit)
    }

    #[inline]
    pub unsafe fn bounded_global_allocation_limit(this: *const Self, val: usize) -> usize {
        rt::clamp(val, (*this).minimum_global_allocation_limit, (*this).maximum_global_allocation_limit)
    }

    #[inline]
    pub unsafe fn AtLeast(this: *mut Self, new_min_old_gen_limit: usize, new_min_global_limit: usize) {
        (*this).minimum_old_generation_allocation_limit =
            Self::bounded_old_generation_allocation_limit(this, new_min_old_gen_limit);
        (*this).minimum_global_allocation_limit = Self::bounded_global_allocation_limit(this, new_min_global_limit);
    }

    #[inline]
    pub unsafe fn AtMost(this: *mut Self, new_max_old_gen_limit: usize, new_max_global_limit: usize) {
        (*this).maximum_old_generation_allocation_limit =
            Self::bounded_old_generation_allocation_limit(this, new_max_old_gen_limit);
        (*this).maximum_global_allocation_limit = Self::bounded_global_allocation_limit(this, new_max_global_limit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLimits {
    pub heap_: *mut Heap,
    pub initial_max_old_generation_size_: usize,
    pub initial_old_generation_size_: usize,
    // Before the first full GC the old generation allocation limit is considered
    // to be *not* configured (unless initial limits were provided by the
    // embedder, see below). In this mode V8 starts with a very large old
    // generation allocation limit initially. Minor GCs may then shrink this
    // initial limit down until the first full GC computes a proper old generation
    // allocation limit in Heap::RecomputeLimits. The old generation allocation
    // limit is then considered to be configured for all subsequent GCs. After the
    // first full GC this field is only ever reset for top context disposals.
    pub using_initial_limit_: atomic_bool,
    // Full garbage collections can be skipped if the old generation size
    // is below this threshold.
    pub min_old_generation_size_: usize,
    // If the old generation size exceeds this limit, then V8 will
    // crash with out-of-memory error.
    pub max_old_generation_size_: atomic_usize,
    // TODO(mlippautz): Clarify whether this should take some embedder
    // configurable limit into account.
    pub min_global_memory_size_: usize,
    pub max_global_memory_size_: atomic_usize,
    // The size of objects in old generation after the last MarkCompact GC.
    pub old_generation_size_at_last_gc_: usize,
    // The wasted bytes in old generation after the last MarkCompact GC.
    pub old_generation_wasted_at_last_gc_: usize,
    // The size of embedder memory after the last MarkCompact GC.
    pub embedder_size_at_last_gc_: usize,
    // The size of combined young, old and embedder objects after the last
    // MarkCompact GC, excluding external memory. This is used to estimate the
    // relative cost of a Full GC.
    pub total_size_excluding_external_at_last_gc_: usize,
    // Caches the amount of external memory registered at the last MC.
    pub external_memory_low_since_last_gc_: atomic_usize,
    // The limit when to trigger memory pressure from the API.
    pub external_memory_limit_for_interrupt_: atomic_usize,
    // Limit that triggers a global GC on the next (normally caused) GC.  This
    // is checked when we have already decided to do a GC to help determine
    // which collector to invoke, before expanding a paged space in the old
    // generation and on every allocation in large object space.
    pub old_generation_allocation_limit_: atomic_usize,
    pub global_allocation_limit_: atomic_usize,
}

impl HeapLimits {
    #[inline]
    pub unsafe fn using_initial_limit(this: *const Self) -> bool {
        __atomic_base_bool_0::load(&raw const (*this).using_initial_limit_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn old_generation_allocation_limit(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).old_generation_allocation_limit_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn global_allocation_limit(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).global_allocation_limit_.base.base, memory_order_relaxed)
    }

    // This guards against too eager finalization in small heaps.
    // The number is chosen based on v8.browsing_mobile on Nexus 7v2.
    pub const kMarginForSmallHeaps: usize = (32 * MB as u32) as usize;
}

pub static HeapLimits_kMarginForSmallHeaps_: rt::Const<usize> = rt::Const::new(HeapLimits::kMarginForSmallHeaps);

impl HeapLimits {
    // Overshoot margin is 50% of allocation limit or half-way to the max heap
    // with special handling of small heaps.
    #[inline]
    pub unsafe fn old_generation_overshoot_margin(this: *const Self) -> usize {
        // It's possible for current size to go beyond max size, in which case the
        // limit also goes over. We consider the margin is 0 to avoid underflow
        // below.
        if Self::old_generation_allocation_limit(this) > Self::max_old_generation_size(this) {
            return 0;
        }
        *min_usize(
            max_usize(&(Self::old_generation_allocation_limit(this) / 2), HeapLimits_kMarginForSmallHeaps_.p()),
            &(Self::max_old_generation_size(this).wrapping_sub(Self::old_generation_allocation_limit(this)) / 2),
        )
    }

    #[inline]
    pub unsafe fn global_overshoot_margin(this: *const Self) -> usize {
        // It's possible for current size to go beyond max size, in which case the
        // limit also goes over. We consider the margin is 0 to avoid underflow
        // below.
        if Self::global_allocation_limit(this) > Self::max_global_memory_size(this) {
            return 0;
        }
        *min_usize(
            max_usize(&(Self::global_allocation_limit(this) / 2), HeapLimits_kMarginForSmallHeaps_.p()),
            &(Self::max_global_memory_size(this).wrapping_sub(Self::global_allocation_limit(this)) / 2),
        )
    }

    #[inline]
    pub unsafe fn min_global_memory_size(this: *const Self) -> usize { (*this).min_global_memory_size_ }

    #[inline]
    pub unsafe fn max_global_memory_size(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).max_global_memory_size_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn initial_max_old_generation_size(this: *const Self) -> usize {
        (*this).initial_max_old_generation_size_
    }

    #[inline]
    pub unsafe fn min_old_generation_size(this: *const Self) -> usize { (*this).min_old_generation_size_ }

    #[inline]
    pub unsafe fn max_old_generation_size(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).max_old_generation_size_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn external_memory_low_since_last_gc(this: *const Self) -> usize {
        __atomic_base_usize_0::load(
            &raw const (*this).external_memory_low_since_last_gc_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn external_memory_limit_for_interrupt(this: *const Self) -> usize {
        __atomic_base_usize_0::load(
            &raw const (*this).external_memory_limit_for_interrupt_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_using_initial_limit(this: *mut Self, value: bool) {
        __atomic_base_bool_0::store(&raw mut (*this).using_initial_limit_.base, value, memory_order_relaxed);
    }

    pub const kExternalAllocationLimitForInterrupt: usize = (128 * KB) as usize;

    #[inline]
    pub unsafe fn tracer(this: *mut Self) -> *mut GCTracer { Heap::tracer((*this).heap_) }
}
