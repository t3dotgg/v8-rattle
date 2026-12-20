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

use crate::imports::{get_stack_trace, now, raw_log, raw_log_2};
use crate::lib::absl::base::log_severity::log_severity;
use crate::lib::absl::base::no_destructor::NoDestructor;
use crate::lib::absl::profiling::internal::sample_recorder::{Sample, SampleRecorder};
use crate::lib::absl::time::time::Time;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseFn_2, AtomicBaseForceState, AtomicBaseI32, AtomicBaseTrue, AtomicBaseUsize, AtomicI32,
    AtomicPtr, AtomicUsize, CxxAtomicImplForceState, CxxAtomicImplI32, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl, atomic,
};
use crate::lib::utility::exchange;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler_force_weak_definition::absl_container_internal_sample_everything;

/// Stores information about a sampled hashtable.  All mutations to this *must*
/// be made through `Record*` functions below.  All reads from this *must* only
/// occur in the callback to `HashtablezSampler::iterate`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezInfo {
    pub base: Sample,
    /// These fields are mutated by the various Record* APIs and need to be
    /// thread-safe.
    pub capacity: AtomicUsize,
    pub size: AtomicUsize,
    pub num_erases: AtomicUsize,
    pub num_rehashes: AtomicUsize,
    pub max_probe_length: AtomicUsize,
    pub total_probe_length: AtomicUsize,
    pub hashes_bitwise_or: AtomicUsize,
    pub hashes_bitwise_and: AtomicUsize,
    pub max_reserve: AtomicUsize,
    pub create_time: Time,
    pub depth: u32,
    /// The SOO capacity for this table in elements (not bytes). Note that sampled
    /// tables are never SOO because we need to store the infoz handle on the heap.
    /// Tables that would be SOO if not sampled should have: soo_capacity > 0 &&
    /// size <= soo_capacity && max_reserve <= soo_capacity.
    pub soo_capacity: u16,
    pub stack: [*mut rt::c_void; HashtablezInfo::MAX_STACK_DEPTH as usize],
    /// How big is the slot in bytes?
    pub inline_element_size: usize,
    /// sizeof(key_type)
    pub key_size: usize,
    /// sizeof(value_type)
    pub value_size: usize,
}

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
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn unregister(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_sampled(self) -> bool { false }

    #[inline]
    pub unsafe fn record_storage_changed(this: *mut Self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn record_rehash(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn record_reservation(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn record_insert_miss(this: *mut Self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn record_erase(this: *mut Self) {}
}

/// Returns true if the next table should be sampled.
/// This function updates the global state.
/// If the function returns true, actual sampling should be done by calling
/// forced_try_sample().
#[inline]
pub unsafe fn should_sample_next_table() -> bool { false }

pub static G_HASHTABLEZ_ENABLED: rt::Global<atomic<bool, AtomicBaseBool>> = rt::Global::zeroed();

pub static G_HASHTABLEZ_SAMPLE_PARAMETER: rt::Global<AtomicI32> = rt::Global::new(AtomicI32 {
    base: AtomicBaseTrue::<i32> {
        base: AtomicBaseI32 {
            __a: CxxAtomicImplI32 {
                base: __cxx_atomic_base_impl::<i32> { __a_value: 1024 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

pub static G_HASHTABLEZ_CONFIG_LISTENER: rt::Global<AtomicPtr<Option<unsafe fn()>>> = rt::Global::zeroed();

pub unsafe fn trigger_hashtablez_config_listener() {
    let listener =
        AtomicBaseFn_2::load(G_HASHTABLEZ_CONFIG_LISTENER.p() as *const AtomicBaseFn_2, MEMORY_ORDER_ACQUIRE);
    if !listener.is_none() {
        rt::known(listener)();
    }
}

/// Returns a global Sampler.
pub unsafe fn global_hashtablez_sampler() -> *mut SampleRecorder {
    if GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD.begin() {
        NoDestructor::<SampleRecorder>::construct(GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER.p());
        GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD.end();
    }
    NoDestructor::<SampleRecorder>::deref(GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER.p())
}

pub static GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER: rt::Global<NoDestructor<SampleRecorder>> = rt::Global::zeroed();

pub static GLOBAL_HASHTABLEZ_SAMPLER_SAMPLER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl HashtablezInfo {
    /// Constructs the object but does not fill in any fields.
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Sample) = Sample::new();
        (*this).capacity = AtomicUsize::new();
        (*this).size = AtomicUsize::new();
        (*this).num_erases = AtomicUsize::new();
        (*this).num_rehashes = AtomicUsize::new();
        (*this).max_probe_length = AtomicUsize::new();
        (*this).total_probe_length = AtomicUsize::new();
        (*this).hashes_bitwise_or = AtomicUsize::new();
        (*this).hashes_bitwise_and = AtomicUsize::new();
        (*this).max_reserve = AtomicUsize::new();
        Time::construct(&raw mut (*this).create_time);
    }

    pub unsafe fn destroy(this: *mut Self) {}

    /// Puts the object into a clean state, fills in the logically `const` members,
    /// blocking for any readers that are currently sampling the object.
    pub unsafe fn prepare_for_sampling(
        this: *mut Self,
        stride: isize,
        inline_element_size_value: usize,
        key_size_value: usize,
        value_size_value: usize,
        soo_capacity_value: u16,
    ) {
        AtomicBaseUsize::store(&raw mut (*this).capacity.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).size.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).num_erases.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).num_rehashes.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).max_probe_length.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).total_probe_length.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).hashes_bitwise_or.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).hashes_bitwise_and.base.base, !0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).max_reserve.base.base, 0, MEMORY_ORDER_RELAXED);
        (*this).create_time = now();
        (*this).base.weight = stride;
        // The inliner makes hardcoded skip_count difficult (especially when combined
        // with LTO).  We use the ability to exclude stacks by regex when encoding
        // instead.
        (*this).depth = get_stack_trace(
            &raw mut (*this).stack as *mut *mut rt::c_void,
            Self::MAX_STACK_DEPTH,
            /* skip_count= */ 0,
        ) as u32;
        (*this).inline_element_size = inline_element_size_value;
        (*this).key_size = key_size_value;
        (*this).value_size = value_size_value;
        (*this).soo_capacity = soo_capacity_value;
    }
}

pub unsafe fn should_force_sampling() -> bool {
    let mut state = AtomicBaseForceState::load(GLOBAL_STATE.p() as *const AtomicBaseForceState, MEMORY_ORDER_RELAXED);
    if matches!(state, ForceState::DontForce) {
        return false;
    }
    if matches!(state, ForceState::Uninitialized) {
        state = if absl_container_internal_sample_everything() { ForceState::Force } else { ForceState::DontForce };
        AtomicBaseForceState::store(GLOBAL_STATE.p() as *mut AtomicBaseForceState, state, MEMORY_ORDER_RELAXED);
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

pub static GLOBAL_STATE: rt::Global<atomic<ForceState, AtomicBaseForceState>> =
    rt::Global::new(atomic::<ForceState, AtomicBaseForceState> {
        base: AtomicBaseForceState {
            __a: CxxAtomicImplForceState {
                base: __cxx_atomic_base_impl::<ForceState> { __a_value: ForceState::Uninitialized },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
        _of: std::marker::PhantomData,
    });

/// Returns a sampling handle.
/// Must be called only if HashSetShouldBeSampled() returned true.
/// Returned handle still can be unsampled if sampling is not possible or if
/// `info.is_hashtablez_enabled` is false.
pub unsafe fn forced_try_sample(p1: *const HashtableTypeInfo) -> HashtablezInfoHandle {
    HashtablezInfoHandle::new(std::ptr::null_mut::<rt::c_void>())
}

/// In case sampling needs to be disabled and re-enabled in tests, this function
/// can be used to reset the sampling state for the current thread.
/// It is useful to avoid sampling attempts and sampling delays in tests.
pub unsafe fn test_only_refresh_sampling_state_for_current_thread() {}

pub unsafe fn sample_slow(
    next_sample: *mut SamplingState,
    mut inline_element_size: usize,
    mut key_size: usize,
    mut value_size: usize,
    mut soo_capacity: u16,
) -> *mut HashtablezInfo {
    if should_force_sampling() {
        (*next_sample).next_sample = 1;
        let old_stride = exchange::<isize, i32, i32>(&raw mut (*next_sample).sample_stride, 1);
        let result = SampleRecorder::register(
            global_hashtablez_sampler(),
            &raw const old_stride,
            &raw mut inline_element_size,
            &raw mut key_size,
            &raw mut value_size,
            &raw mut soo_capacity,
        );
        return result;
    }
    *next_sample = SamplingState { next_sample: isize::MAX, sample_stride: isize::MAX };
    std::ptr::null_mut::<HashtablezInfo>()
}

pub unsafe fn unsample_slow(info: *mut HashtablezInfo) {
    SampleRecorder::unregister(global_hashtablez_sampler(), info);
}

pub unsafe fn record_rehash_slow(info: *mut HashtablezInfo, mut total_probe_length: usize) {
    total_probe_length /= 16;
    AtomicBaseUsize::store(&raw mut (*info).total_probe_length.base.base, total_probe_length, MEMORY_ORDER_RELAXED);
    AtomicBaseUsize::store(&raw mut (*info).num_erases.base.base, 0, MEMORY_ORDER_RELAXED);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    AtomicBaseUsize::store(
        &raw mut (*info).num_rehashes.base.base,
        1usize.wrapping_add(AtomicBaseUsize::load(&raw const (*info).num_rehashes.base.base, MEMORY_ORDER_RELAXED)),
        MEMORY_ORDER_RELAXED,
    );
}

pub unsafe fn record_reservation_slow(info: *mut HashtablezInfo, target_capacity: usize) {
    AtomicBaseUsize::store(
        &raw mut (*info).max_reserve.base.base,
        AtomicBaseUsize::load(&raw const (*info).max_reserve.base.base, MEMORY_ORDER_RELAXED).max(target_capacity),
        MEMORY_ORDER_RELAXED,
    );
}

pub unsafe fn record_cleared_reservation_slow(info: *mut HashtablezInfo) {
    AtomicBaseUsize::store(&raw mut (*info).max_reserve.base.base, 0, MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_storage_changed_slow(info: *mut HashtablezInfo, size: usize, capacity: usize) {
    AtomicBaseUsize::store(&raw mut (*info).size.base.base, size, MEMORY_ORDER_RELAXED);
    AtomicBaseUsize::store(&raw mut (*info).capacity.base.base, capacity, MEMORY_ORDER_RELAXED);
    if size == 0 {
        // This is a clear, reset the total/num_erases too.
        AtomicBaseUsize::store(&raw mut (*info).total_probe_length.base.base, 0, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*info).num_erases.base.base, 0, MEMORY_ORDER_RELAXED);
    }
}

pub unsafe fn record_insert_miss_slow(info: *mut HashtablezInfo, hash: usize, distance_from_desired: usize) {
    // SwissTables probe in groups of 16, so scale this to count items probes and
    // not offset from desired.
    let mut probe_length = distance_from_desired;
    probe_length /= 16;
    AtomicBaseTrue::<usize>::fetch_and(&raw mut (*info).hashes_bitwise_and.base, hash, MEMORY_ORDER_RELAXED);
    AtomicBaseTrue::<usize>::fetch_or(&raw mut (*info).hashes_bitwise_or.base, hash, MEMORY_ORDER_RELAXED);
    AtomicBaseUsize::store(
        &raw mut (*info).max_probe_length.base.base,
        AtomicBaseUsize::load(&raw const (*info).max_probe_length.base.base, MEMORY_ORDER_RELAXED).max(probe_length),
        MEMORY_ORDER_RELAXED,
    );
    AtomicBaseTrue::<usize>::fetch_add(&raw mut (*info).total_probe_length.base, probe_length, MEMORY_ORDER_RELAXED);
    AtomicBaseTrue::<usize>::fetch_add(&raw mut (*info).size.base, 1, MEMORY_ORDER_RELAXED);
}

pub unsafe fn record_erase_slow(info: *mut HashtablezInfo) {
    AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*info).size.base, 1, MEMORY_ORDER_RELAXED);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    AtomicBaseUsize::store(
        &raw mut (*info).num_erases.base.base,
        1usize.wrapping_add(AtomicBaseUsize::load(&raw const (*info).num_erases.base.base, MEMORY_ORDER_RELAXED)),
        MEMORY_ORDER_RELAXED,
    );
}

pub unsafe fn set_hashtablez_config_listener(l: Option<unsafe fn()>) {
    AtomicBaseFn_2::store(G_HASHTABLEZ_CONFIG_LISTENER.p() as *mut AtomicBaseFn_2, l, MEMORY_ORDER_RELEASE);
}

/// Enables or disables sampling for Swiss tables.
pub unsafe fn is_hashtablez_enabled() -> bool {
    AtomicBaseBool::load(G_HASHTABLEZ_ENABLED.p() as *const AtomicBaseBool, MEMORY_ORDER_ACQUIRE)
}

pub unsafe fn set_hashtablez_enabled(enabled: bool) {
    set_hashtablez_enabled_internal(enabled);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_enabled_internal(enabled: bool) {
    AtomicBaseBool::store(G_HASHTABLEZ_ENABLED.p() as *mut AtomicBaseBool, enabled, MEMORY_ORDER_RELEASE);
}

/// Sets the rate at which Swiss tables will be sampled.
pub unsafe fn get_hashtablez_sample_parameter() -> i32 {
    AtomicBaseI32::load(&raw const (*G_HASHTABLEZ_SAMPLE_PARAMETER.p()).base.base, MEMORY_ORDER_ACQUIRE)
}

pub unsafe fn set_hashtablez_sample_parameter(rate: i32) {
    set_hashtablez_sample_parameter_internal(rate);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_sample_parameter_internal(rate: i32) {
    if rate > 0 {
        AtomicBaseI32::store(&raw mut (*G_HASHTABLEZ_SAMPLE_PARAMETER.p()).base.base, rate, MEMORY_ORDER_RELEASE);
    } else {
        // NOLINT(runtime/int)
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".as_ptr().add(53);
        raw_log_2(
            log_severity::ERROR,
            absl_raw_log_internal_basename,
            294,
            c"Invalid hashtablez sample rate: %lld".as_ptr(),
            rate as i64,
        );
    }
}

/// Sets a soft max for the number of samples that will be kept.
pub unsafe fn get_hashtablez_max_samples() -> usize { SampleRecorder::get_max_samples(global_hashtablez_sampler()) }

pub unsafe fn set_hashtablez_max_samples(max: usize) {
    set_hashtablez_max_samples_internal(max);
    trigger_hashtablez_config_listener();
}

pub unsafe fn set_hashtablez_max_samples_internal(max: usize) {
    if max > 0 {
        SampleRecorder::set_max_samples(global_hashtablez_sampler(), max);
    } else {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".as_ptr().add(53);
        raw_log(
            log_severity::ERROR,
            absl_raw_log_internal_basename,
            311,
            c"Invalid hashtablez max samples: 0".as_ptr(),
        );
    }
}
