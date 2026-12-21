// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: hashtablez_sampler.h
// -----------------------------------------------------------------------------
//
// This header file defines the API for a low level library to sample hashtables
// and collect runtime statistics about them.
//
// `HashtablezSampler` controls the lifecycle of `HashtablezInfo` objects which
// store information about a single sample.
//
// `Record*` methods store information into samples.
// `Sample()` and `Unsample()` make use of a single global sampler with
// properties controlled by the flags hashtablez_enabled,
// hashtablez_sample_rate, and hashtablez_max_samples.
//
// WARNING
//
// Using this sampling API may cause sampled Swiss tables to use the global
// allocator (operator `new`) in addition to any custom allocator.  If you
// are using a table in an unusual circumstance where allocation or calling a
// linux syscall is unacceptable, this could interfere.
//
// This utility is internal-only. Use at your own risk.
//
// From third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc, third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h

use std::marker::PhantomData;
use crate::imports::{get_stack_trace, now, raw_log, raw_log_2};
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::base::no_destructor::NoDestructor;
use crate::lib::absl::profiling::internal::sample_recorder::{HashtablezSampler, Sample};
use crate::lib::absl::time::time::Time;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicForceState, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::utility::exchange;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler_force_weak_definition::absl_container_internal_sample_everything;
use rt::{Place as _, Ptr, Text as _};

/// Stores information about a sampled hashtable.  All mutations to this *must*
/// be made through `Record*` functions below.  All reads from this *must* only
/// occur in the callback to `HashtablezSampler::iterate`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezInfo {
    pub base: Sample,
    /// These fields are mutated by the various Record* APIs and need to be
    /// thread-safe.
    pub capacity: atomic<usize, __atomic_base<usize>>,
    pub size: atomic<usize, __atomic_base<usize>>,
    pub num_erases: atomic<usize, __atomic_base<usize>>,
    pub num_rehashes: atomic<usize, __atomic_base<usize>>,
    pub max_probe_length: atomic<usize, __atomic_base<usize>>,
    pub total_probe_length: atomic<usize, __atomic_base<usize>>,
    pub hashes_bitwise_or: atomic<usize, __atomic_base<usize>>,
    pub hashes_bitwise_and: atomic<usize, __atomic_base<usize>>,
    pub max_reserve: atomic<usize, __atomic_base<usize>>,
    pub create_time: Time,
    pub depth: u32,
    /// The SOO capacity for this table in elements (not bytes). Note that sampled
    /// tables are never SOO because we need to store the infoz handle on the heap.
    /// Tables that would be SOO if not sampled should have: soo_capacity > 0 &&
    /// size <= soo_capacity && max_reserve <= soo_capacity.
    pub soo_capacity: u16,
    pub stack: [Ptr<rt::c_void>; HashtablezInfo::MAX_STACK_DEPTH as usize],
    /// How big is the slot in bytes?
    pub inline_element_size: usize,
    /// sizeof(key_type)
    pub key_size: usize,
    /// sizeof(value_type)
    pub value_size: usize,
}

rt::derives!(HashtablezInfo, base: Sample);

impl HashtablezInfo {
    /// All of the fields below are set by `prepare_for_sampling`, they must not be
    /// mutated in `Record*` functions.  They are logically `const` in that sense.
    /// These are guarded by init_mu, but that is not externalized to clients,
    /// which can read them only during `SampleRecorder::iterate` which will hold
    /// the lock.
    pub const MAX_STACK_DEPTH: i32 = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingState {
    pub next_sample: isize,
    /// When we make a sampling decision, we record that distance so we can weight
    /// each sample.
    pub sample_stride: isize,
}

/// Ensure that when Hashtablez is turned off at compile time, HashtablezInfo can
/// be removed by the linker, in order to reduce the binary size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezInfoHandle {
    pub _empty: u8,
}

impl HashtablezInfoHandle {
    #[inline]
    pub unsafe fn new(p1: Ptr<rt::c_void>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn unregister(&self) {}

    #[inline]
    pub unsafe fn is_sampled(self) -> bool { false }

    #[inline]
    pub unsafe fn record_storage_changed(&self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn record_rehash(&self, p1: usize) {}

    #[inline]
    pub unsafe fn record_reservation(&self, p1: usize) {}

    #[inline]
    pub unsafe fn record_insert_miss(&self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn record_erase(&self) {}
}

/// Returns true if the next table should be sampled.
/// This function updates the global state.
/// If the function returns true, actual sampling should be done by calling
/// forced_try_sample().
#[inline]
pub unsafe fn should_sample_next_table() -> bool { false }

pub static G_HASHTABLEZ_ENABLED: rt::Global<AtomicBool> = rt::Global::zeroed();

pub static G_HASHTABLEZ_SAMPLE_PARAMETER: rt::Global<atomic<i32, __atomic_base<i32>>> =
    rt::Global::new(atomic::<i32, __atomic_base<i32>> {
        base: __atomic_base::<i32> {
            base: AtomicBaseFalse::<i32, __cxx_atomic_base_impl<i32>> {
                __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                    base: __cxx_atomic_base_impl::<i32> { __a_value: 1024 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
    });

#[cfg(not(feature = "libv8.so"))]
pub static G_HASHTABLEZ_CONFIG_LISTENER: rt::Global<AtomicPtr<Option<unsafe fn()>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn trigger_hashtablez_config_listener() {
    let listener = G_HASHTABLEZ_CONFIG_LISTENER.p().load(MEMORY_ORDER_ACQUIRE);
    if listener.is_some() {
        rt::known(listener)();
    }
}

/// Returns a global Sampler.
pub unsafe fn global_hashtablez_sampler() -> Ptr<HashtablezSampler> {
    if GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD.begin() {
        GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER.p().construct();
        GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD.end();
    }
    (*GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER.p()).deref()
}

pub static GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER: rt::Global<NoDestructor<HashtablezSampler>> = rt::Global::zeroed();

pub static GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl HashtablezInfo {
    /// Constructs the object but does not fill in any fields.
    pub unsafe fn construct(&self) {
        *self.p().cast::<Sample>().m() = Sample::new();
        self.m().capacity = atomic::<usize, __atomic_base<usize>>::new();
        self.m().size = atomic::<usize, __atomic_base<usize>>::new();
        self.m().num_erases = atomic::<usize, __atomic_base<usize>>::new();
        self.m().num_rehashes = atomic::<usize, __atomic_base<usize>>::new();
        self.m().max_probe_length = atomic::<usize, __atomic_base<usize>>::new();
        self.m().total_probe_length = atomic::<usize, __atomic_base<usize>>::new();
        self.m().hashes_bitwise_or = atomic::<usize, __atomic_base<usize>>::new();
        self.m().hashes_bitwise_and = atomic::<usize, __atomic_base<usize>>::new();
        self.m().max_reserve = atomic::<usize, __atomic_base<usize>>::new();
        self.create_time.construct();
    }

    pub unsafe fn destroy(&self) {}

    /// Puts the object into a clean state, fills in the logically `const` members,
    /// blocking for any readers that are currently sampling the object.
    pub unsafe fn prepare_for_sampling(
        &self,
        stride: isize,
        inline_element_size_value: usize,
        key_size_value: usize,
        value_size_value: usize,
        soo_capacity_value: u16,
    ) {
        self.capacity.store(0, MEMORY_ORDER_RELAXED);
        self.size.store(0, MEMORY_ORDER_RELAXED);
        self.num_erases.store(0, MEMORY_ORDER_RELAXED);
        self.num_rehashes.store(0, MEMORY_ORDER_RELAXED);
        self.max_probe_length.store(0, MEMORY_ORDER_RELAXED);
        self.total_probe_length.store(0, MEMORY_ORDER_RELAXED);
        self.hashes_bitwise_or.store(0, MEMORY_ORDER_RELAXED);
        self.hashes_bitwise_and.store(!0, MEMORY_ORDER_RELAXED);
        self.max_reserve.store(0, MEMORY_ORDER_RELAXED);
        self.m().create_time = now();
        self.m().weight = stride;
        // The inliner makes hardcoded skip_count difficult (especially when combined
        // with LTO).  We use the ability to exclude stacks by regex when encoding
        // instead.
        self.m().depth = get_stack_trace(
            self.stack.p().raw() as *mut Ptr<rt::c_void>,
            Self::MAX_STACK_DEPTH,
            /* skip_count= */ 0,
        ) as u32;
        self.m().inline_element_size = inline_element_size_value;
        self.m().key_size = key_size_value;
        self.m().value_size = value_size_value;
        self.m().soo_capacity = soo_capacity_value;
    }
}

pub unsafe fn should_force_sampling() -> bool {
    let mut state = AtomicBaseFalse::<ForceState, __cxx_atomic_base_impl<ForceState>>::load(
        &*GLOBAL_STATE.p(),
        MEMORY_ORDER_RELAXED,
    );
    if matches!(state, ForceState::DontForce) {
        return false;
    }
    if matches!(state, ForceState::Uninitialized) {
        state = if absl_container_internal_sample_everything() { ForceState::Force } else { ForceState::DontForce };
        AtomicBaseFalse::<ForceState, __cxx_atomic_base_impl<ForceState>>::store(
            &*GLOBAL_STATE.p(),
            state,
            MEMORY_ORDER_RELAXED,
        );
    }
    matches!(state, ForceState::Force)
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForceState {
    DontForce,
    Force,
    Uninitialized,
}

pub static GLOBAL_STATE: rt::Global<AtomicForceState> = rt::Global::new(AtomicForceState {
    base: AtomicBaseFalse::<ForceState, __cxx_atomic_base_impl<ForceState>> {
        __a: __cxx_atomic_impl::<ForceState, __cxx_atomic_base_impl<ForceState>> {
            base: __cxx_atomic_base_impl::<ForceState> { __a_value: ForceState::Uninitialized },
            _of: PhantomData,
        },
        _of: PhantomData,
    },
    _of: PhantomData,
});

/// Returns a sampling handle.
/// Must be called only if HashSetShouldBeSampled() returned true.
/// Returned handle still can be unsampled if sampling is not possible or if
/// `info.is_hashtablez_enabled` is false.
pub unsafe fn forced_try_sample(p1: Ptr<HashtableTypeInfo>) -> HashtablezInfoHandle {
    HashtablezInfoHandle::new(Ptr::null())
}

/// In case sampling needs to be disabled and re-enabled in tests, this function
/// can be used to reset the sampling state for the current thread.
/// It is useful to avoid sampling attempts and sampling delays in tests.
pub unsafe fn test_only_refresh_sampling_state_for_current_thread() {}

pub unsafe fn sample_slow(
    next_sample: Ptr<SamplingState>,
    mut inline_element_size: usize,
    mut key_size: usize,
    mut value_size: usize,
    mut soo_capacity: u16,
) -> Ptr<HashtablezInfo> {
    if should_force_sampling() {
        next_sample.m().next_sample = 1;
        let old_stride = exchange(next_sample.sample_stride.p(), 1);
        let result = global_hashtablez_sampler().register(
            old_stride.p(),
            inline_element_size.p(),
            key_size.p(),
            value_size.p(),
            soo_capacity.p(),
        );
        return result;
    }
    *next_sample.m() = SamplingState { next_sample: isize::MAX, sample_stride: isize::MAX };
    Ptr::null()
}

pub unsafe fn unsample_slow(info: Ptr<HashtablezInfo>) { global_hashtablez_sampler().unregister(info); }

pub unsafe fn record_rehash_slow(info: Ptr<HashtablezInfo>, mut total_probe_length: usize) {
    total_probe_length /= 16;
    info.total_probe_length.store(total_probe_length, MEMORY_ORDER_RELAXED);
    info.num_erases.store(0, MEMORY_ORDER_RELAXED);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    info.num_rehashes.store(1usize.wrapping_add(info.num_rehashes.load(MEMORY_ORDER_RELAXED)), MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_reservation_slow(info: Ptr<HashtablezInfo>, target_capacity: usize) {
    info.max_reserve.store(info.max_reserve.load(MEMORY_ORDER_RELAXED).max(target_capacity), MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_cleared_reservation_slow(info: Ptr<HashtablezInfo>) {
    info.max_reserve.store(0, MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_storage_changed_slow(info: Ptr<HashtablezInfo>, size: usize, capacity: usize) {
    info.size.store(size, MEMORY_ORDER_RELAXED);
    info.capacity.store(capacity, MEMORY_ORDER_RELAXED);
    if size == 0 {
        // This is a clear, reset the total/num_erases too.
        info.total_probe_length.store(0, MEMORY_ORDER_RELAXED);
        info.num_erases.store(0, MEMORY_ORDER_RELAXED);
    }
}

pub unsafe fn record_insert_miss_slow(info: Ptr<HashtablezInfo>, hash: usize, distance_from_desired: usize) {
    // SwissTables probe in groups of 16, so scale this to count items probes and
    // not offset from desired.
    let mut probe_length = distance_from_desired;
    probe_length /= 16;
    info.hashes_bitwise_and.fetch_and(hash, MEMORY_ORDER_RELAXED);
    info.hashes_bitwise_or.fetch_or(hash, MEMORY_ORDER_RELAXED);
    info.max_probe_length
        .store(info.max_probe_length.load(MEMORY_ORDER_RELAXED).max(probe_length), MEMORY_ORDER_RELAXED);
    info.total_probe_length.fetch_add(probe_length, MEMORY_ORDER_RELAXED);
    info.size.fetch_add(1, MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_erase_slow(info: Ptr<HashtablezInfo>) {
    info.size.fetch_sub(1, MEMORY_ORDER_RELAXED);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    info.num_erases.store(1usize.wrapping_add(info.num_erases.load(MEMORY_ORDER_RELAXED)), MEMORY_ORDER_RELAXED);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_hashtablez_config_listener(l: Option<unsafe fn()>) {
    G_HASHTABLEZ_CONFIG_LISTENER.p().store(l, MEMORY_ORDER_RELEASE);
}

/// Enables or disables sampling for Swiss tables.
pub unsafe fn is_hashtablez_enabled() -> bool {
    AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*G_HASHTABLEZ_ENABLED.p(), MEMORY_ORDER_ACQUIRE)
}

pub unsafe fn set_hashtablez_enabled(enabled: bool) {
    set_hashtablez_enabled_internal(enabled);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_enabled_internal(enabled: bool) {
    AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
        &*G_HASHTABLEZ_ENABLED.p(),
        enabled,
        MEMORY_ORDER_RELEASE,
    );
}

/// Sets the rate at which Swiss tables will be sampled.
pub unsafe fn get_hashtablez_sample_parameter() -> i32 { G_HASHTABLEZ_SAMPLE_PARAMETER.p().load(MEMORY_ORDER_ACQUIRE) }

pub unsafe fn set_hashtablez_sample_parameter(rate: i32) {
    set_hashtablez_sample_parameter_internal(rate);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_sample_parameter_internal(rate: i32) {
    if rate > 0 {
        G_HASHTABLEZ_SAMPLE_PARAMETER.p().store(rate, MEMORY_ORDER_RELEASE);
    } else {
        // NOLINT(runtime/int)
        let absl_raw_log_internal_basename =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".p().add(53);
        raw_log_2(
            log_severity::ERROR,
            absl_raw_log_internal_basename.raw(),
            294,
            c"Invalid hashtablez sample rate: %lld".as_ptr(),
            rate as i64,
        );
    }
}

/// Sets a soft max for the number of samples that will be kept.
pub unsafe fn get_hashtablez_max_samples() -> usize { global_hashtablez_sampler().get_max_samples() }

pub unsafe fn set_hashtablez_max_samples(max: usize) {
    set_hashtablez_max_samples_internal(max);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_max_samples_internal(max: usize) {
    if max > 0 {
        global_hashtablez_sampler().set_max_samples(max);
    } else {
        let absl_raw_log_internal_basename =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".p().add(53);
        raw_log(
            log_severity::ERROR,
            absl_raw_log_internal_basename.raw(),
            311,
            c"Invalid hashtablez max samples: 0".as_ptr(),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/hashtablez_sampler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
