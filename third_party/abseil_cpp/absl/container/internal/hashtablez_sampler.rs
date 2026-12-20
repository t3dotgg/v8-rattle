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

use crate::imports::{GetStackTrace, Now, RawLog_31c60, RawLog_bf69f};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr___atomic_base_fn_0_d1535, __Cr_atomic_d82f7, __Cr_atomic_d8969,
    __atomic_base_ForceState_0, __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_usize_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__atomic::support::{__cxx_atomic_impl_ForceState, __cxx_atomic_impl_i32};
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__utility::exchange::exchange_isize_i32;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::log_severity;
use crate::lib::third_party::abseil_cpp::absl::base::no_destructor::NoDestructor;
use crate::lib::third_party::abseil_cpp::absl::profiling::internal::sample_recorder::{
    HashtablezSampler, Sample_HashtablezInfo,
};
use crate::lib::third_party::abseil_cpp::absl::time::time::Time;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashtableTypeInfo;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler_force_weak_definition::AbslContainerInternalSampleEverything;

pub static g_hashtablez_enabled: rt::Global<__Cr_atomic_d82f7<bool, __atomic_base_bool_0>> = rt::Global::zeroed();

pub static g_hashtablez_sample_parameter: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __Cr___atomic_base_b8bb1::<i32> {
        base: __atomic_base_i32_0 {
            __a_: __cxx_atomic_impl_i32 {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<i32> { __a_value: 1024 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

pub static g_hashtablez_config_listener: rt::Global<__Cr_atomic_d8969<Option<unsafe fn()>>> = rt::Global::zeroed();

pub unsafe fn TriggerHashtablezConfigListener() {
    let listener = __Cr___atomic_base_fn_0_d1535::__Cr_load_memory_order_const_a0a8f(
        g_hashtablez_config_listener.p() as *const __Cr___atomic_base_fn_0_d1535,
        memory_order_acquire,
    );
    if !listener.is_none() {
        rt::known(listener)();
    }
}

/// Returns a global Sampler.
pub unsafe fn GlobalHashtablezSampler() -> *mut HashtablezSampler {
    if GlobalHashtablezSampler_sampler_guard.begin() {
        NoDestructor::<HashtablezSampler, 704>::absl_ctor_0_121_57627(GlobalHashtablezSampler_sampler.p());
        GlobalHashtablezSampler_sampler_guard.end();
    }
    NoDestructor::<HashtablezSampler, 704>::op_deref(GlobalHashtablezSampler_sampler.p())
}

pub static GlobalHashtablezSampler_sampler: rt::Global<NoDestructor<HashtablezSampler, 704>> = rt::Global::zeroed();

pub static GlobalHashtablezSampler_sampler_guard: rt::StaticGuard = rt::StaticGuard::new();

impl HashtablezInfo {
    /// Constructs the object but does not fill in any fields.
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Sample_HashtablezInfo) = Sample_HashtablezInfo::new();
        (*this).capacity = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).size = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).num_erases = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).num_rehashes = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).max_probe_length = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).total_probe_length = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).hashes_bitwise_or = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).hashes_bitwise_and = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).max_reserve = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        Time::ctor(&raw mut (*this).create_time);
    }

    pub unsafe fn dtor(this: *mut Self) {}

    /// Puts the object into a clean state, fills in the logically `const` members,
    /// blocking for any readers that are currently sampling the object.
    pub unsafe fn PrepareForSampling(
        this: *mut Self,
        stride: isize,
        inline_element_size_value: usize,
        key_size_value: usize,
        value_size_value: usize,
        soo_capacity_value: u16,
    ) {
        __atomic_base_usize_0::store(&raw mut (*this).capacity.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).size.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).num_erases.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).num_rehashes.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).max_probe_length.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).total_probe_length.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).hashes_bitwise_or.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).hashes_bitwise_and.base.base, !0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).max_reserve.base.base, 0, memory_order_relaxed);
        (*this).create_time = Now();
        (*this).base.weight = stride;
        // The inliner makes hardcoded skip_count difficult (especially when combined
        // with LTO).  We use the ability to exclude stacks by regex when encoding
        // instead.
        (*this).depth = GetStackTrace(
            &raw mut (*this).stack as *mut *mut rt::c_void,
            Self::kMaxStackDepth,
            /* skip_count= */ 0,
        ) as u32;
        (*this).inline_element_size = inline_element_size_value;
        (*this).key_size = key_size_value;
        (*this).value_size = value_size_value;
        (*this).soo_capacity = soo_capacity_value;
    }
}

pub unsafe fn ShouldForceSampling() -> bool {
    let mut state = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
        ShouldForceSampling_global_state.p() as *const __atomic_base_ForceState_0,
        memory_order_relaxed,
    );
    if state == kDontForce {
        return false;
    }
    if state == kUninitialized {
        state = if AbslContainerInternalSampleEverything() { kForce } else { kDontForce };
        __atomic_base_ForceState_0::store(
            ShouldForceSampling_global_state.p() as *mut __atomic_base_ForceState_0,
            state,
            memory_order_relaxed,
        );
    }
    state == kForce
}

pub type ShouldForceSampling_ForceState = u32;
pub const kDontForce: ShouldForceSampling_ForceState = 0;
pub const kForce: ShouldForceSampling_ForceState = 1;
pub const kUninitialized: ShouldForceSampling_ForceState = 2;

pub static ShouldForceSampling_global_state: rt::Global<__Cr_atomic_d82f7<u32, __atomic_base_ForceState_0>> =
    rt::Global::new(__Cr_atomic_d82f7::<u32, __atomic_base_ForceState_0> {
        base: __atomic_base_ForceState_0 {
            __a_: __cxx_atomic_impl_ForceState {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<u32> { __a_value: kUninitialized },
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
pub unsafe fn ForcedTrySample(p1: *const HashtableTypeInfo) -> HashtablezInfoHandle {
    HashtablezInfoHandle::new(std::ptr::null_mut::<rt::c_void>())
}

/// In case sampling needs to be disabled and re-enabled in tests, this function
/// can be used to reset the sampling state for the current thread.
/// It is useful to avoid sampling attempts and sampling delays in tests.
pub unsafe fn TestOnlyRefreshSamplingStateForCurrentThread() {}

pub unsafe fn SampleSlow(
    next_sample: *mut SamplingState,
    mut inline_element_size: usize,
    mut key_size: usize,
    mut value_size: usize,
    mut soo_capacity: u16,
) -> *mut HashtablezInfo {
    if ShouldForceSampling() {
        (*next_sample).next_sample = 1;
        let old_stride = exchange_isize_i32(&raw mut (*next_sample).sample_stride, 1);
        let result = HashtablezSampler::Register_isize_ref_6879(
            GlobalHashtablezSampler(),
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

pub unsafe fn UnsampleSlow(info: *mut HashtablezInfo) {
    HashtablezSampler::Unregister(GlobalHashtablezSampler(), info);
}

pub unsafe fn RecordRehashSlow(info: *mut HashtablezInfo, mut total_probe_length: usize) {
    total_probe_length = total_probe_length / 16;
    __atomic_base_usize_0::store(
        &raw mut (*info).total_probe_length.base.base,
        total_probe_length,
        memory_order_relaxed,
    );
    __atomic_base_usize_0::store(&raw mut (*info).num_erases.base.base, 0, memory_order_relaxed);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    __atomic_base_usize_0::store(
        &raw mut (*info).num_rehashes.base.base,
        1usize.wrapping_add(__atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).num_rehashes.base.base,
            memory_order_relaxed,
        )),
        memory_order_relaxed,
    );
}

pub unsafe fn RecordReservationSlow(info: *mut HashtablezInfo, target_capacity: usize) {
    __atomic_base_usize_0::store(
        &raw mut (*info).max_reserve.base.base,
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).max_reserve.base.base,
            memory_order_relaxed,
        )
        .max(target_capacity),
        memory_order_relaxed,
    );
}

pub unsafe fn RecordClearedReservationSlow(info: *mut HashtablezInfo) {
    __atomic_base_usize_0::store(&raw mut (*info).max_reserve.base.base, 0, memory_order_relaxed);
}

pub unsafe fn RecordStorageChangedSlow(info: *mut HashtablezInfo, size: usize, capacity: usize) {
    __atomic_base_usize_0::store(&raw mut (*info).size.base.base, size, memory_order_relaxed);
    __atomic_base_usize_0::store(&raw mut (*info).capacity.base.base, capacity, memory_order_relaxed);
    if size == 0 {
        // This is a clear, reset the total/num_erases too.
        __atomic_base_usize_0::store(&raw mut (*info).total_probe_length.base.base, 0, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*info).num_erases.base.base, 0, memory_order_relaxed);
    }
}

pub unsafe fn RecordInsertMissSlow(info: *mut HashtablezInfo, hash: usize, distance_from_desired: usize) {
    // SwissTables probe in groups of 16, so scale this to count items probes and
    // not offset from desired.
    let mut probe_length = distance_from_desired;
    probe_length = probe_length / 16;
    __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
        &raw mut (*info).hashes_bitwise_and.base,
        hash,
        memory_order_relaxed,
    );
    __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
        &raw mut (*info).hashes_bitwise_or.base,
        hash,
        memory_order_relaxed,
    );
    __atomic_base_usize_0::store(
        &raw mut (*info).max_probe_length.base.base,
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).max_probe_length.base.base,
            memory_order_relaxed,
        )
        .max(probe_length),
        memory_order_relaxed,
    );
    __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
        &raw mut (*info).total_probe_length.base,
        probe_length,
        memory_order_relaxed,
    );
    __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(&raw mut (*info).size.base, 1, memory_order_relaxed);
}

pub unsafe fn RecordEraseSlow(info: *mut HashtablezInfo) {
    __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*info).size.base, 1, memory_order_relaxed);
    // There is only one concurrent writer, so `load` then `store` is sufficient
    // instead of using `fetch_add`.
    __atomic_base_usize_0::store(
        &raw mut (*info).num_erases.base.base,
        1usize.wrapping_add(__atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*info).num_erases.base.base,
            memory_order_relaxed,
        )),
        memory_order_relaxed,
    );
}

pub unsafe fn SetHashtablezConfigListener(l: Option<unsafe fn()>) {
    __Cr___atomic_base_fn_0_d1535::store(
        g_hashtablez_config_listener.p() as *mut __Cr___atomic_base_fn_0_d1535,
        l,
        memory_order_release,
    );
}

/// Enables or disables sampling for Swiss tables.
pub unsafe fn IsHashtablezEnabled() -> bool {
    __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
        g_hashtablez_enabled.p() as *const __atomic_base_bool_0,
        memory_order_acquire,
    )
}

pub unsafe fn SetHashtablezEnabled(enabled: bool) {
    SetHashtablezEnabledInternal(enabled);
    TriggerHashtablezConfigListener();
}

pub unsafe fn SetHashtablezEnabledInternal(enabled: bool) {
    __atomic_base_bool_0::store(g_hashtablez_enabled.p() as *mut __atomic_base_bool_0, enabled, memory_order_release);
}

/// Sets the rate at which Swiss tables will be sampled.
pub unsafe fn GetHashtablezSampleParameter() -> i32 {
    __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
        &raw const (*g_hashtablez_sample_parameter.p()).base.base,
        memory_order_acquire,
    )
}

pub unsafe fn SetHashtablezSampleParameter(rate: i32) {
    SetHashtablezSampleParameterInternal(rate);
    TriggerHashtablezConfigListener();
}

pub unsafe fn SetHashtablezSampleParameterInternal(rate: i32) {
    if rate > 0 {
        __atomic_base_i32_0::store(&raw mut (*g_hashtablez_sample_parameter.p()).base.base, rate, memory_order_release);
    } else {
        // NOLINT(runtime/int)
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".as_ptr().add(53);
        RawLog_bf69f(
            log_severity::kError,
            absl_raw_log_internal_basename,
            294,
            c"Invalid hashtablez sample rate: %lld".as_ptr(),
            rate as i64,
        );
    }
}

/// Sets a soft max for the number of samples that will be kept.
pub unsafe fn GetHashtablezMaxSamples() -> usize { HashtablezSampler::GetMaxSamples(GlobalHashtablezSampler()) }

pub unsafe fn SetHashtablezMaxSamples(max: usize) {
    SetHashtablezMaxSamplesInternal(max);
    TriggerHashtablezConfigListener();
}

pub unsafe fn SetHashtablezMaxSamplesInternal(max: usize) {
    if max > 0 {
        HashtablezSampler::SetMaxSamples(GlobalHashtablezSampler(), max);
    } else {
        let absl_raw_log_internal_basename: *const i8 =
            c"../../third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.cc".as_ptr().add(53);
        RawLog_31c60(
            log_severity::kError,
            absl_raw_log_internal_basename,
            311,
            c"Invalid hashtablez max samples: 0".as_ptr(),
        );
    }
}

/// Stores information about a sampled hashtable.  All mutations to this *must*
/// be made through `Record*` functions below.  All reads from this *must* only
/// occur in the callback to `HashtablezSampler::Iterate`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtablezInfo {
    pub base: Sample_HashtablezInfo,
    /// These fields are mutated by the various Record* APIs and need to be
    /// thread-safe.
    pub capacity: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub size: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub num_erases: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub num_rehashes: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_probe_length: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_probe_length: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub hashes_bitwise_or: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub hashes_bitwise_and: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_reserve: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub create_time: Time,
    pub depth: u32,
    /// The SOO capacity for this table in elements (not bytes). Note that sampled
    /// tables are never SOO because we need to store the infoz handle on the heap.
    /// Tables that would be SOO if not sampled should have: soo_capacity > 0 &&
    /// size <= soo_capacity && max_reserve <= soo_capacity.
    pub soo_capacity: u16,
    pub stack: [*mut rt::c_void; HashtablezInfo::kMaxStackDepth as usize],
    /// How big is the slot in bytes?
    pub inline_element_size: usize,
    /// sizeof(key_type)
    pub key_size: usize,
    /// sizeof(value_type)
    pub value_size: usize,
}

impl HashtablezInfo {
    /// All of the fields below are set by `PrepareForSampling`, they must not be
    /// mutated in `Record*` functions.  They are logically `const` in that sense.
    /// These are guarded by init_mu, but that is not externalized to clients,
    /// which can read them only during `SampleRecorder::Iterate` which will hold
    /// the lock.
    pub const kMaxStackDepth: i32 = 64;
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
    pub unsafe fn Unregister(this: *mut Self) {}

    #[inline]
    pub unsafe fn IsSampled(self) -> bool { false }

    #[inline]
    pub unsafe fn RecordStorageChanged(this: *mut Self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn RecordRehash(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn RecordReservation(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn RecordInsertMiss(this: *mut Self, p1: usize, p2: usize) {}

    #[inline]
    pub unsafe fn RecordErase(this: *mut Self) {}
}

/// Returns true if the next table should be sampled.
/// This function updates the global state.
/// If the function returns true, actual sampling should be done by calling
/// ForcedTrySample().
#[inline]
pub unsafe fn ShouldSampleNextTable() -> bool { false }
