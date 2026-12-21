// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-controller.cc, src/heap/heap-controller.h

use std::marker::PhantomData;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_isolate::ResourceConstraints;
use crate::lib::algorithm::{clamp, max, min};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::optional::optional_2;
use crate::src::base::logging::{check_ge, check_lt_2};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::{DstRangeRelationToSrcRangeImpl_2, IntegerRepresentation};
use crate::src::common::globals::HeapGrowingMode;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{Heap, LimitsComputationResult};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseControllerTrait {
    pub _empty: u8,
}

impl BaseControllerTrait {
    pub const MIN_GROWING_FACTOR: f64 = 1.1;

    pub const MAX_GROWING_FACTOR: f64 = 4.0;

    pub const CONSERVATIVE_GROWING_FACTOR: f64 = 1.3;

    pub const TARGET_MUTATOR_UTILIZATION: f64 = 0.97;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapTrait {
    pub _empty: u8,
}

pub static V8_HEAP_TRAIT_NAME: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"HeapController"));

impl V8HeapTrait {
    pub const MINIMUM_ALLOCATION_LIMIT_GROWING_STEP: usize = (8 * MB) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalMemoryTrait {
    pub _empty: u8,
}

pub static GLOBAL_MEMORY_TRAIT_NAME: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"GlobalMemoryController"));

impl GlobalMemoryTrait {
    pub const MINIMUM_ALLOCATION_LIMIT_GROWING_STEP: usize = (8 * MB) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryController<Trait> {
    pub _empty: u8,
    pub _of: PhantomData<Trait>,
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
    // DCHECK_LE(minimum_old_generation_allocation_limit, maximum_old_generation_allocation_limit);
    pub unsafe fn bounded_old_generation_allocation_limit(&self, val: usize) -> usize {
        *clamp(
            val.p(),
            self.minimum_old_generation_allocation_limit.p(),
            self.maximum_old_generation_allocation_limit.p(),
        )
    }

    #[inline]
    // DCHECK_LE(minimum_global_allocation_limit, maximum_global_allocation_limit);
    pub unsafe fn bounded_global_allocation_limit(&self, val: usize) -> usize {
        *clamp(val.p(), self.minimum_global_allocation_limit.p(), self.maximum_global_allocation_limit.p())
    }

    #[inline]
    pub unsafe fn at_least(&self, new_min_old_gen_limit: usize, new_min_global_limit: usize) {
        self.m().minimum_old_generation_allocation_limit =
            self.bounded_old_generation_allocation_limit(new_min_old_gen_limit);
        self.m().minimum_global_allocation_limit = self.bounded_global_allocation_limit(new_min_global_limit);
    }

    #[inline]
    pub unsafe fn at_most(&self, new_max_old_gen_limit: usize, new_max_global_limit: usize) {
        self.m().maximum_old_generation_allocation_limit =
            self.bounded_old_generation_allocation_limit(new_max_old_gen_limit);
        self.m().maximum_global_allocation_limit = self.bounded_global_allocation_limit(new_max_global_limit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLimits {
    pub heap: Ptr<Heap>,
    pub initial_max_old_generation_size: usize,
    pub initial_old_generation_size: usize,
    /// Before the first full GC the old generation allocation limit is considered
    /// to be *not* configured (unless initial limits were provided by the
    /// embedder, see below). In this mode V8 starts with a very large old
    /// generation allocation limit initially. Minor GCs may then shrink this
    /// initial limit down until the first full GC computes a proper old generation
    /// allocation limit in Heap::recompute_limits. The old generation allocation
    /// limit is then considered to be configured for all subsequent GCs. After the
    /// first full GC this field is only ever reset for top context disposals.
    pub using_initial_limit: AtomicBool,
    /// Full garbage collections can be skipped if the old generation size
    /// is below this threshold.
    pub min_old_generation_size: usize,
    /// If the old generation size exceeds this limit, then V8 will
    /// crash with out-of-memory error.
    pub max_old_generation_size: atomic<usize, __atomic_base<usize>>,
    /// TODO(mlippautz): Clarify whether this should take some embedder
    /// configurable limit into account.
    pub min_global_memory_size: usize,
    pub max_global_memory_size: atomic<usize, __atomic_base<usize>>,
    /// The size of objects in old generation after the last mark_compact GC.
    pub old_generation_size_at_last_gc: usize,
    /// The wasted bytes in old generation after the last mark_compact GC.
    pub old_generation_wasted_at_last_gc: usize,
    /// The size of embedder memory after the last mark_compact GC.
    pub embedder_size_at_last_gc: usize,
    /// The size of combined young, old and embedder objects after the last
    /// mark_compact GC, excluding external memory. This is used to estimate the
    /// relative cost of a Full GC.
    pub total_size_excluding_external_at_last_gc: usize,
    /// Caches the amount of external memory registered at the last MC.
    pub external_memory_low_since_last_gc: atomic<usize, __atomic_base<usize>>,
    /// The limit when to trigger memory pressure from the API.
    pub external_memory_limit_for_interrupt: atomic<usize, __atomic_base<usize>>,
    /// Limit that triggers a global GC on the next (normally caused) GC.  This
    /// is checked when we have already decided to do a GC to help determine
    /// which collector to invoke, before expanding a paged space in the old
    /// generation and on every allocation in large object space.
    pub old_generation_allocation_limit: atomic<usize, __atomic_base<usize>>,
    pub global_allocation_limit: atomic<usize, __atomic_base<usize>>,
}

impl HeapLimits {
    #[inline]
    pub unsafe fn using_initial_limit(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.using_initial_limit, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn old_generation_allocation_limit(&self) -> usize {
        self.old_generation_allocation_limit.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn global_allocation_limit(&self) -> usize { self.global_allocation_limit.load(MEMORY_ORDER_RELAXED) }

    /// This guards against too eager finalization in small heaps.
    /// The number is chosen based on v8.browsing_mobile on Nexus 7v2.
    pub const MARGIN_FOR_SMALL_HEAPS: usize = (32 * MB as u32) as usize;
}

pub static MARGIN_FOR_SMALL_HEAPS_STATIC: rt::Const<usize> = rt::Const::new(HeapLimits::MARGIN_FOR_SMALL_HEAPS);

impl HeapLimits {
    /// Overshoot margin is 50% of allocation limit or half-way to the max heap
    /// with special handling of small heaps.
    #[inline]
    pub unsafe fn old_generation_overshoot_margin(&self) -> usize {
        // It's possible for current size to go beyond max size, in which case the
        // limit also goes over. We consider the margin is 0 to avoid underflow
        // below.
        if self.old_generation_allocation_limit() > self.max_old_generation_size() {
            return 0;
        }
        *min(
            max(Ptr::to(&mut (self.old_generation_allocation_limit() / 2)), MARGIN_FOR_SMALL_HEAPS_STATIC.p()),
            Ptr::to(&mut (self.max_old_generation_size().wrapping_sub(self.old_generation_allocation_limit()) / 2)),
        )
    }

    #[inline]
    pub unsafe fn global_overshoot_margin(&self) -> usize {
        // It's possible for current size to go beyond max size, in which case the
        // limit also goes over. We consider the margin is 0 to avoid underflow
        // below.
        if self.global_allocation_limit() > self.max_global_memory_size() {
            return 0;
        }
        *min(
            max(Ptr::to(&mut (self.global_allocation_limit() / 2)), MARGIN_FOR_SMALL_HEAPS_STATIC.p()),
            Ptr::to(&mut (self.max_global_memory_size().wrapping_sub(self.global_allocation_limit()) / 2)),
        )
    }

    #[inline]
    pub unsafe fn min_global_memory_size(&self) -> usize { self.min_global_memory_size }

    #[inline]
    pub unsafe fn max_global_memory_size(&self) -> usize { self.max_global_memory_size.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn initial_max_old_generation_size(&self) -> usize { self.initial_max_old_generation_size }

    #[inline]
    pub unsafe fn min_old_generation_size(&self) -> usize { self.min_old_generation_size }

    #[inline]
    pub unsafe fn max_old_generation_size(&self) -> usize { self.max_old_generation_size.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn external_memory_low_since_last_gc(&self) -> usize {
        self.external_memory_low_since_last_gc.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn external_memory_limit_for_interrupt(&self) -> usize {
        self.external_memory_limit_for_interrupt.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_using_initial_limit(&self, value: bool) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.using_initial_limit,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    pub const EXTERNAL_ALLOCATION_LIMIT_FOR_INTERRUPT: usize = (128 * KB) as usize;

    #[inline]
    pub unsafe fn tracer(&self) -> Ptr<GCTracer> { self.heap.tracer() }
}

pub unsafe fn maximum_global_memory_size_from_v8_size(v8_limit: usize) -> usize {
    saturated_cast::<
        _,
        _,
        { SATURATE_FAST_OP_IS_SUPPORTED_2 },
        SaturateFastOp<usize, usize>,
        DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
    >(v8_limit.wrapping_mul(V8_FLAGS.maximum_global_heap_limit_factor.to_value() as usize))
}

pub unsafe fn sqrt_allocation_limit_factor_from_growing_mode(growing_mode: HeapGrowingMode) -> f64 {
    match growing_mode {
        HeapGrowingMode::Conservative | HeapGrowingMode::Minimal => {
            V8_FLAGS.sqrt_allocation_limits_minimal_factor.to_value() as f64
        }
        HeapGrowingMode::Slow => V8_FLAGS.sqrt_allocation_limits_slow_factor.to_value() as f64,
        HeapGrowingMode::Default => V8_FLAGS.sqrt_allocation_limits_factor.to_value() as f64,
    }
}

impl<Trait: Copy> MemoryController<Trait> {
    pub unsafe fn compute_sqrt_limit(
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
        // `total_size_excluding_external_at_last_gc`, which includes young
        // objects and excludes external memory, for both old gen or global limit.
        let computed_limit = heap_size_at_last_gc as f64
            + limit_factor * rt::math::sqrt(allocation_speed * total_size_of_objects as f64);
        let min_limit = V8_FLAGS.sqrt_allocation_limits_min_growing_factor.to_value() * heap_size_at_last_gc as f64;
        let max_limit = V8_FLAGS.sqrt_allocation_limits_max_growing_factor.to_value() * heap_size_at_last_gc as f64;
        rt::f64_to_usize(*clamp(computed_limit.p(), min_limit.p(), max_limit.p()))
    }

    pub unsafe fn max_growing_factor(physical_memory: usize, max_heap_size: usize) -> f64 {
        let min_small_factor: f64 = 1.3;
        let max_small_factor: f64 = 2.0;
        let high_factor: f64 = 4.0;
        let max_heap_size_threshold: usize =
            1024usize.wrapping_mul(Heap::heap_limit_multiplier(physical_memory)).wrapping_mul(MB as usize);
        // If we are on a device with lots of memory, we allow a high heap
        // growing factor.
        if max_heap_size >= max_heap_size_threshold {
            return high_factor;
        }
        let max_size = max_heap_size.max(Heap::DEFAULT_MIN_HEAP_SIZE);
        // DCHECK_GE(max_size, Heap::DEFAULT_MIN_HEAP_SIZE);
        // DCHECK_LT(max_size, max_heap_size_threshold);
        // On smaller devices we linearly scale the factor: C+(D-C)*(X-A)/(B-A)
        let factor = min_small_factor
            + (max_small_factor - min_small_factor) * max_size.wrapping_sub(Heap::DEFAULT_MIN_HEAP_SIZE) as f64
                / max_heap_size_threshold.wrapping_sub(Heap::DEFAULT_MIN_HEAP_SIZE) as f64;
        factor
    }

    /// Given GC speed in bytes per ms, the allocation throughput in bytes per ms
    /// (mutator speed), this function returns the heap growing factor that will
    /// achieve the target_mutator_utilization if the GC speed and the mutator speed
    /// remain the same until the next GC.
    ///
    /// For a fixed time-frame T = TM + TG, the mutator utilization is the ratio
    /// TM / (TM + TG), where TM is the time spent in the mutator and TG is the
    /// time spent in the garbage collector.
    ///
    /// Let MU be target_mutator_utilization, the desired mutator utilization for
    /// the time-frame from the end of the current GC to the end of the next GC.
    /// Based on the MU we can compute the heap growing factor F as
    ///
    /// F = R * (1 - MU) / (R * (1 - MU) - MU), where R = gc_speed / mutator_speed.
    ///
    /// This formula can be derived as follows.
    ///
    /// F = Limit / Live by definition, where the Limit is the allocation limit,
    /// and the Live is size of live objects.
    /// Let’s assume that we already know the Limit. Then:
    ///   TG = Limit / gc_speed
    ///   TM = (TM + TG) * MU, by definition of MU.
    ///   TM = TG * MU / (1 - MU)
    ///   TM = Limit *  MU / (gc_speed * (1 - MU))
    /// On the other hand, if the allocation throughput remains constant:
    ///   Limit = Live + TM * allocation_throughput = Live + TM * mutator_speed
    /// Solving it for TM, we get
    ///   TM = (Limit - Live) / mutator_speed
    /// Combining the two equation for TM:
    ///   (Limit - Live) / mutator_speed = Limit * MU / (gc_speed * (1 - MU))
    ///   (Limit - Live) = Limit * MU * mutator_speed / (gc_speed * (1 - MU))
    /// substitute R = gc_speed / mutator_speed
    ///   (Limit - Live) = Limit * MU  / (R * (1 - MU))
    /// substitute F = Limit / Live
    ///   F - 1 = F * MU  / (R * (1 - MU))
    ///   F - F * MU / (R * (1 - MU)) = 1
    ///   F * (1 - MU / (R * (1 - MU))) = 1
    ///   F * (R * (1 - MU) - MU) / (R * (1 - MU)) = 1
    ///   F = R * (1 - MU) / (R * (1 - MU) - MU)
    pub unsafe fn dynamic_growing_factor(gc_speed: optional_2<f64>, mutator_speed: f64, max_factor: f64) -> f64 {
        // DCHECK_LE(Trait::MIN_GROWING_FACTOR, max_factor);
        // DCHECK_GE(Trait::MAX_GROWING_FACTOR, max_factor);
        if !gc_speed.to_bool() || mutator_speed == 0.0 {
            return max_factor;
        }
        let speed_ratio = *gc_speed.deref_mut() / mutator_speed;
        let a = speed_ratio * (1.0 - BaseControllerTrait::TARGET_MUTATOR_UTILIZATION);
        let b = speed_ratio * (1.0 - BaseControllerTrait::TARGET_MUTATOR_UTILIZATION)
            - BaseControllerTrait::TARGET_MUTATOR_UTILIZATION;
        // The factor is a / b, but we need to check for small b first.
        let mut factor: f64 = if a < b * max_factor { a / b } else { max_factor };
        // DCHECK_LE(factor, max_factor);
        factor = rt::max(factor, BaseControllerTrait::MIN_GROWING_FACTOR);
        factor
    }
}

impl MemoryController<GlobalMemoryTrait> {
    pub unsafe fn growing_factor(
        isolate: Ptr<Isolate>,
        physical_memory: usize,
        max_heap_size: usize,
        gc_speed: optional_2<f64>,
        mutator_speed: f64,
        growing_mode: HeapGrowingMode,
    ) -> f64 {
        let max_factor = Self::max_growing_factor(physical_memory, max_heap_size);
        let mut factor = Self::dynamic_growing_factor(gc_speed, mutator_speed, max_factor);
        match growing_mode {
            HeapGrowingMode::Conservative | HeapGrowingMode::Slow => {
                factor = rt::min(factor, BaseControllerTrait::CONSERVATIVE_GROWING_FACTOR);
            }
            HeapGrowingMode::Minimal => {
                factor = BaseControllerTrait::MIN_GROWING_FACTOR;
            }
            HeapGrowingMode::Default => {}
        }
        if V8_FLAGS.heap_growing_percent.to_value() > 0 {
            factor = 1.0 + V8_FLAGS.heap_growing_percent.to_value() as f64 / 100.0;
        }
        if V8_FLAGS.trace_gc_verbose.to_value() {
            isolate.print_with_timestamp(
                c"[%s] factor %.1f based on mu=%.3f, speed_ratio=%.f (gc=%.f, mutator=%.f)\n".p(),
                rt::va!(
                    GLOBAL_MEMORY_TRAIT_NAME.p().cast::<i8>(),
                    factor,
                    BaseControllerTrait::TARGET_MUTATOR_UTILIZATION,
                    gc_speed.value_or_2(Ptr::to(&mut 0)) / mutator_speed,
                    gc_speed.value_or_2(Ptr::to(&mut 0)),
                    mutator_speed
                ),
            );
        }
        factor
    }
}

impl MemoryController<V8HeapTrait> {
    pub unsafe fn growing_factor(
        isolate: Ptr<Isolate>,
        physical_memory: usize,
        max_heap_size: usize,
        gc_speed: optional_2<f64>,
        mutator_speed: f64,
        growing_mode: HeapGrowingMode,
    ) -> f64 {
        let max_factor = Self::max_growing_factor(physical_memory, max_heap_size);
        let mut factor = Self::dynamic_growing_factor(gc_speed, mutator_speed, max_factor);
        match growing_mode {
            HeapGrowingMode::Conservative | HeapGrowingMode::Slow => {
                factor = rt::min(factor, BaseControllerTrait::CONSERVATIVE_GROWING_FACTOR);
            }
            HeapGrowingMode::Minimal => {
                factor = BaseControllerTrait::MIN_GROWING_FACTOR;
            }
            HeapGrowingMode::Default => {}
        }
        if V8_FLAGS.heap_growing_percent.to_value() > 0 {
            factor = 1.0 + V8_FLAGS.heap_growing_percent.to_value() as f64 / 100.0;
        }
        if V8_FLAGS.trace_gc_verbose.to_value() {
            isolate.print_with_timestamp(
                c"[%s] factor %.1f based on mu=%.3f, speed_ratio=%.f (gc=%.f, mutator=%.f)\n".p(),
                rt::va!(
                    V8_HEAP_TRAIT_NAME.p().cast::<i8>(),
                    factor,
                    BaseControllerTrait::TARGET_MUTATOR_UTILIZATION,
                    gc_speed.value_or_2(Ptr::to(&mut 0)) / mutator_speed,
                    gc_speed.value_or_2(Ptr::to(&mut 0)),
                    mutator_speed
                ),
            );
        }
        factor
    }
}

impl V8HeapTrait {
    pub unsafe fn bound_allocation_limit(
        current_size: usize,
        mut limit: usize,
        min_size: usize,
        max_size: usize,
        new_space_capacity: usize,
    ) -> usize {
        check_lt_2!(0, current_size, c"0 < current_size");
        limit = limit
            .max(current_size.wrapping_add(Self::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP))
            .wrapping_add(new_space_capacity);
        let halfway_to_the_max = current_size.wrapping_add(max_size) / 2;
        saturated_cast::<
            _,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(*clamp(limit.p(), min_size.p(), halfway_to_the_max.p()))
    }
}

impl GlobalMemoryTrait {
    pub unsafe fn bound_allocation_limit(
        current_size: usize,
        mut limit: usize,
        min_size: usize,
        max_size: usize,
        new_space_capacity: usize,
    ) -> usize {
        check_lt_2!(0, current_size, c"0 < current_size");
        limit = limit
            .max(current_size.wrapping_add(Self::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP))
            .wrapping_add(new_space_capacity);
        let halfway_to_the_max = current_size.wrapping_add(max_size) / 2;
        let result = *clamp(limit.p(), min_size.p(), halfway_to_the_max.p());
        saturated_cast::<
            _,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<usize, usize>,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(result.max(current_size.wrapping_add(Self::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP)))
    }
}

impl HeapLimits {
    pub unsafe fn global_memory_size_from_v8_size(v8_size: usize) -> usize {
        let global_memory_to_v8_ratio: usize = 2;
        usize::MAX.min(v8_size.wrapping_mul(global_memory_to_v8_ratio))
    }

    pub unsafe fn at_least_current_limits(&self) -> HeapLimitBounds {
        HeapLimitBounds {
            minimum_old_generation_allocation_limit: self.old_generation_allocation_limit(),
            maximum_old_generation_allocation_limit: usize::MAX,
            minimum_global_allocation_limit: self.global_allocation_limit(),
            maximum_global_allocation_limit: usize::MAX,
        }
    }

    pub unsafe fn at_most_current_limits(&self) -> HeapLimitBounds {
        HeapLimitBounds {
            minimum_old_generation_allocation_limit: 0,
            maximum_old_generation_allocation_limit: self.old_generation_allocation_limit(),
            minimum_global_allocation_limit: 0,
            maximum_global_allocation_limit: self.global_allocation_limit(),
        }
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        constraints: Ptr<ResourceConstraints>,
        max_old_generation_size: usize,
        initial_old_generation_size: usize,
    ) {
        self.m().heap = heap;
        self.m().initial_max_old_generation_size = 0;
        self.m().initial_old_generation_size = 0;
        self.m().using_initial_limit = AtomicBool::from_value(true);
        self.m().min_old_generation_size = 0;
        self.m().max_old_generation_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().min_global_memory_size = 0;
        self.m().max_global_memory_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().old_generation_size_at_last_gc = 0;
        self.m().old_generation_wasted_at_last_gc = 0;
        self.m().embedder_size_at_last_gc = 0;
        self.m().total_size_excluding_external_at_last_gc = 0;
        self.m().external_memory_low_since_last_gc = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().external_memory_limit_for_interrupt =
            atomic::<usize, __atomic_base<usize>>::from_value(Self::EXTERNAL_ALLOCATION_LIMIT_FOR_INTERRUPT);
        self.m().old_generation_allocation_limit = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().global_allocation_limit = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().initial_old_generation_size = initial_old_generation_size;
        self.m().initial_max_old_generation_size = max_old_generation_size;
        self.set_maximum_sizes(max_old_generation_size, constraints.physical_memory_size_in_bytes());
        self.reset_allocation_limit();
    }

    pub unsafe fn update_allocation_limits(
        &self,
        mode: HeapGrowingMode,
        boundaries: Ptr<HeapLimitBounds>,
        caller: Ptr<i8>,
    ) -> LimitsComputationResult {
        rt::dcheck!(!self.using_initial_limit());
        self.tracer().record_gc_size_counters();
        let v8_gc_speed = self.tracer().old_generation_speed_in_bytes_per_millisecond();
        let v8_mutator_speed = self.tracer().old_generation_allocation_throughput_in_bytes_per_millisecond();
        let v8_growing_factor = MemoryController::<V8HeapTrait>::growing_factor(
            self.isolate(),
            self.heap.physical_memory(),
            self.max_old_generation_size(),
            v8_gc_speed,
            v8_mutator_speed,
            mode,
        );
        let embedder_gc_speed = self.tracer().embedder_speed_in_bytes_per_millisecond();
        let embedder_speed = self.tracer().embedder_allocation_throughput_in_bytes_per_millisecond();
        let embedder_growing_factor: f64 = if embedder_gc_speed.has_value() && embedder_speed > 0.0 {
            MemoryController::<GlobalMemoryTrait>::growing_factor(
                self.isolate(),
                self.heap.physical_memory(),
                self.max_global_memory_size(),
                embedder_gc_speed,
                embedder_speed,
                mode,
            )
        } else {
            BaseControllerTrait::MIN_GROWING_FACTOR
        };
        let new_space_capacity = self.heap.new_space_target_capacity();
        let old_gen_consumed_bytes_at_last_gc = self.old_generation_consumed_bytes_at_last_gc();
        let global_growing_factor: f64 = rt::max(v8_growing_factor, embedder_growing_factor);
        let external_growing_factor: f64 =
            rt::min(global_growing_factor, V8_FLAGS.external_memory_max_growing_factor.value());
        rt::dcheck!(global_growing_factor > 0.0);
        rt::dcheck!(external_growing_factor > 0.0);
        let global_consumed_bytes_at_last_gc = self.global_consumed_bytes_at_last_gc();
        let computed_old_generation_allocation_limit: usize;
        let computed_global_allocation_limit: usize;
        if V8_FLAGS.sqrt_allocation_limits.to_value() {
            let limit_factor = sqrt_allocation_limit_factor_from_growing_mode(mode);
            computed_old_generation_allocation_limit = MemoryController::<V8HeapTrait>::compute_sqrt_limit(
                old_gen_consumed_bytes_at_last_gc,
                v8_mutator_speed,
                self.total_size_excluding_external_at_last_gc,
                limit_factor,
            );
            let global_mutator_speed = v8_mutator_speed
                + embedder_speed
                + self.tracer().external_allocation_throughput_in_bytes_per_millisecond();
            computed_global_allocation_limit = MemoryController::<GlobalMemoryTrait>::compute_sqrt_limit(
                global_consumed_bytes_at_last_gc,
                global_mutator_speed,
                self.total_size_excluding_external_at_last_gc,
                limit_factor,
            );
        } else {
            computed_old_generation_allocation_limit =
                rt::f64_to_usize(old_gen_consumed_bytes_at_last_gc as f64 * v8_growing_factor);
            let global_consumed_bytes_baseline =
                old_gen_consumed_bytes_at_last_gc.wrapping_add(self.embedder_size_at_last_gc);
            computed_global_allocation_limit = rt::f64_to_usize(
                global_consumed_bytes_baseline as f64 * global_growing_factor
                    + self.external_memory_low_since_last_gc() as f64 * external_growing_factor,
            );
        }
        let preliminary_old_generation_allocation_limit = V8HeapTrait::bound_allocation_limit(
            old_gen_consumed_bytes_at_last_gc,
            computed_old_generation_allocation_limit,
            self.min_old_generation_size,
            self.max_old_generation_size(),
            new_space_capacity,
        );
        let preliminary_global_allocation_limit = GlobalMemoryTrait::bound_allocation_limit(
            global_consumed_bytes_at_last_gc,
            computed_global_allocation_limit,
            self.min_global_memory_size,
            self.max_global_memory_size(),
            new_space_capacity,
        );
        // Now enforce provided boundaries on computed/preliminary limits.
        let next_old_generation_allocation_limit =
            boundaries.bounded_old_generation_allocation_limit(preliminary_old_generation_allocation_limit);
        let next_global_allocation_limit =
            boundaries.bounded_global_allocation_limit(preliminary_global_allocation_limit);
        check_ge!(
            next_global_allocation_limit,
            next_old_generation_allocation_limit,
            c"next_global_allocation_limit >= next_old_generation_allocation_limit"
        );
        self.set_allocation_limit(
            next_old_generation_allocation_limit,
            next_global_allocation_limit,
            c"UpdateAllocationLimits".p(),
        );
        LimitsComputationResult {
            old_generation_allocation_limit: next_old_generation_allocation_limit,
            global_allocation_limit: next_global_allocation_limit,
        }
    }

    /// When old generation allocation limit is not configured (before the first full
    /// GC), this method shrinks the initial very large old generation size. This
    /// method can only shrink allocation limits but not increase it again.
    pub unsafe fn shrink_allocation_limit_if_not_configured(
        &self,
        old_generation_consumed: usize,
        global_consumed: usize,
    ) {
        if !self.using_initial_limit() {
            return;
        }
        let mut new_old_generation_allocation_limit = old_generation_consumed
            .wrapping_add(V8HeapTrait::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP)
            .max(rt::f64_to_usize(
                self.old_generation_allocation_limit() as f64 * (self.tracer().average_survival_ratio() / 1e02),
            ));
        new_old_generation_allocation_limit =
            new_old_generation_allocation_limit.min(self.old_generation_allocation_limit());
        let mut new_global_allocation_limit = global_consumed
            .wrapping_add(GlobalMemoryTrait::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP)
            .max(rt::f64_to_usize(
                self.global_allocation_limit() as f64 * (self.tracer().average_survival_ratio() / 1e02),
            ));
        new_global_allocation_limit = new_global_allocation_limit.min(self.global_allocation_limit());
        self.set_allocation_limit(
            new_old_generation_allocation_limit,
            new_global_allocation_limit,
            c"ShrinkAllocationLimitIfNotConfigured".p(),
        );
    }

    /// Sets allocation limits for both old generation and the global heap.
    pub unsafe fn set_allocation_limit(
        &self,
        new_old_generation_allocation_limit: usize,
        new_global_allocation_limit: usize,
        reason: Ptr<i8>,
    ) {
        check_ge!(
            new_global_allocation_limit,
            new_old_generation_allocation_limit,
            c"new_global_allocation_limit >= new_old_generation_allocation_limit"
        );
        self.old_generation_allocation_limit.store(new_old_generation_allocation_limit, MEMORY_ORDER_RELAXED);
        self.global_allocation_limit.store(new_global_allocation_limit, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn reset_allocation_limit(&self) {
        self.set_allocation_limit(
            self.initial_old_generation_size,
            Self::global_memory_size_from_v8_size(self.initial_old_generation_size),
            c"ResetAllocationLimit".p(),
        );
        self.set_using_initial_limit(true);
    }

    pub unsafe fn set_maximum_sizes(&self, max_old_generation_size: usize, physical_memory: usize) {
        self.max_old_generation_size.store(max_old_generation_size, MEMORY_ORDER_RELAXED);
        self.max_global_memory_size.store(
            if V8_FLAGS.enforce_global_heap_limit.to_value() {
                maximum_global_memory_size_from_v8_size(max_old_generation_size)
            } else {
                Self::global_memory_size_from_v8_size(max_old_generation_size)
            },
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn maybe_reset_maximum_sizes(&self, physical_memory: usize) {
        if self.initial_max_old_generation_size < self.max_old_generation_size() {
            self.set_maximum_sizes(self.initial_max_old_generation_size, physical_memory);
        }
    }

    /// Sets max/min old generation size and computes the new global heap limit
    /// from it.
    pub unsafe fn set_minimum_sizes(&self, min_old_generation_size: usize, physical_memory: usize) {
        self.m().min_old_generation_size = min_old_generation_size;
        self.m().min_global_memory_size = Self::global_memory_size_from_v8_size(self.min_old_generation_size);
    }

    pub unsafe fn update_consumed_after_gc(&self) {
        self.m().old_generation_size_at_last_gc = self.heap.old_generation_size_of_objects();
        self.m().old_generation_wasted_at_last_gc = self.heap.old_generation_wasted_bytes();
        self.m().embedder_size_at_last_gc = self.heap.embedder_size_of_objects();
        self.m().total_size_excluding_external_at_last_gc =
            self.heap.size_of_objects().wrapping_add(self.heap.embedder_size_of_objects());
        // The GC may call `UpdateLowSinceMarkCompact` even when
        // `is_external_memory_limit_updates_suspended` is true.
        let external_memory_total = self.heap.external_memory();
        self.update_external_memory_low_since_last_gc(external_memory_total);
        // Limits can now be computed based on estimate from MARK_COMPACT.
        self.set_using_initial_limit(false);
    }

    pub unsafe fn update_external_memory_low_since_last_gc(&self, value: usize) {
        self.external_memory_low_since_last_gc.store(value, MEMORY_ORDER_RELAXED);
        self.update_external_memory_limit_for_interrupt(value);
    }

    pub unsafe fn update_external_memory_limit_for_interrupt(&self, amount: usize) {
        self.external_memory_limit_for_interrupt
            .store(amount.wrapping_add(Self::EXTERNAL_ALLOCATION_LIMIT_FOR_INTERRUPT), MEMORY_ORDER_RELAXED);
    }

    /// Returns the size of objects in old generation after the last mark_compact
    /// GC.
    pub unsafe fn old_generation_consumed_bytes_at_last_gc(&self) -> usize {
        self.old_generation_size_at_last_gc.wrapping_add(self.old_generation_wasted_at_last_gc)
    }

    /// Returns the global amount of bytes after the last mark_compact GC.
    pub unsafe fn global_consumed_bytes_at_last_gc(&self) -> usize {
        self.old_generation_consumed_bytes_at_last_gc()
            .wrapping_add(self.embedder_size_at_last_gc)
            .wrapping_add(self.external_memory_low_since_last_gc())
    }

    pub unsafe fn promoted_since_last_gc(&self, old_generation_size: usize) -> usize {
        if old_generation_size > self.old_generation_size_at_last_gc {
            old_generation_size.wrapping_sub(self.old_generation_size_at_last_gc)
        } else {
            0
        }
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap.isolate() }
}
