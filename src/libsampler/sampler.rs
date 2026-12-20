// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libsampler/sampler.cc, src/libsampler/sampler.h

use crate::imports::{
    NominalCPUFrequency, SetMutexDeadlockDetectionMode, __errno_location, pthread_kill, pthread_self, sigemptyset,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_unwinder::RegisterState;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_i32_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_PlatformData};
use crate::lib::__vector::erase::erase;
use crate::lib::__vector::vector::vector_Sampler_ptr;
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::on_deadlock_cycle;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_vector_Sampler_ptr};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::ucontext_t;
use crate::src::base::lazy_instance::{LazyRecursiveMutex, LeakyObject};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;

impl AtomicGuard {
    /// Attempt to obtain the lock represented by |atomic|. |is_blocking|
    /// determines whether we will block to obtain the lock, or only make one
    /// attempt to gain the lock and then stop. If we fail to gain the lock,
    /// is_success will be false.
    pub unsafe fn ctor(this: *mut Self, atomic: *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>, is_blocking: bool) {
        (*this).atomic_ = atomic;
        (*this).is_success_ = false;
        loop {
            let mut expected = false;
            // We have to use the strong version here for the case where is_blocking
            // is false, and we will only attempt the exchange once.
            (*this).is_success_ = __atomic_base_bool_0::compare_exchange_strong(
                atomic as *mut __atomic_base_bool_0,
                &raw mut expected,
                true,
                memory_order_seq_cst,
            );
            if !(is_blocking && !(*this).is_success_) {
                break;
            }
        }
    }

    /// Releases the lock represented by atomic, if it is held by this guard.
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).is_success_ {
            return;
        }
        __atomic_base_bool_0::store((*this).atomic_ as *mut __atomic_base_bool_0, false, memory_order_seq_cst);
    }

    /// Whether the lock was successfully obtained in the constructor. This will
    /// always be true if is_blocking was true.
    pub unsafe fn is_success(this: *const Self) -> bool { (*this).is_success_ }
}

/// Tracks whether a SIGPROF sent by Sampler::DoSample() is currently in flight
/// for this target thread. Standard SIGPROF signals do not queue in the kernel:
/// multiple pthread_kill(tid, SIGPROF) calls to the same thread (e.g., from
/// back-to-back DoSample() calls or multiple Samplers attached to the same
/// thread) before HandleProfilerSignal runs coalesce into a single signal
/// delivery. Tracking pending state per target thread ensures at most one
/// in-flight SIGPROF per thread and a strict 1-to-1 match between
/// pending_signals_ increments and HandleProfilerSignal deliveries.
///
/// Sampler::PlatformData() is constructed on the target VM thread and captures
/// the address of this thread_local variable so that:
/// 1. The sampler thread can access the target thread's flag via
///    platform_data()->signal_pending().
/// 2. HandleProfilerSignal (running on the target thread) can access
///    signal_pending_on_thread directly without locking or lazy TLS
///    initialization inside the signal handler.
rt::thread_local! { pub static signal_pending_on_thread: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sampler_PlatformData {
    pub vm_tid_: i32,
    pub vm_tself_: usize,
    pub signal_pending_: *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

impl Sampler_PlatformData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vm_tid_: OS::GetCurrentThreadId(),
            vm_tself_: pthread_self(),
            signal_pending_: signal_pending_on_thread.p(),
        }
    }

    #[inline]
    pub unsafe fn vm_tid(this: *const Self) -> i32 { (*this).vm_tid_ }

    #[inline]
    pub unsafe fn vm_tself(this: *const Self) -> usize { (*this).vm_tself_ }

    #[inline]
    pub unsafe fn signal_pending(this: *const Self) -> *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0> {
        (*this).signal_pending_
    }
}

impl SamplerManager {
    /// Add |sampler| to the map if it is not already present.
    pub unsafe fn AddSampler(this: *mut Self, sampler: *mut Sampler) {
        rt::local!(atomic_guard, AtomicGuard);
        AtomicGuard::ctor(atomic_guard, &raw mut (*this).samplers_access_counter_, true);
        let _atomic_guard = rt::guard(atomic_guard);
        let mut thread_id = Sampler_PlatformData::vm_tid(Sampler::platform_data(sampler));
        let it = unordered_map_i32_vector_Sampler_ptr::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).sampler_map_,
            &raw const thread_id,
        );
        if __Cr_op_eq_T_T_95895::<i32, vector_Sampler_ptr>(
            it,
            unordered_map_i32_vector_Sampler_ptr::end(&raw mut (*this).sampler_map_),
        ) {
            let mut samplers = vector_Sampler_ptr::new();
            let _samplers = rt::guard(&raw mut samplers);
            vector_Sampler_ptr::__Cr_push_back_T_7444b(&raw mut samplers, sampler);
            unordered_map_i32_vector_Sampler_ptr::emplace_i32_ref(
                &raw mut (*this).sampler_map_,
                &raw mut thread_id,
                &raw mut samplers,
            );
        } else {
            let mut samplers = &raw mut (*it.op_arrow()).second;
            let sampler_it = __Cr_find_T_T_T_232_a6d55::<Sampler>(
                vector_Sampler_ptr::begin(samplers),
                vector_Sampler_ptr::end(samplers),
                &raw const sampler,
            );
            if __Cr_op_eq_T_T_bc68b::<*mut Sampler>(sampler_it, vector_Sampler_ptr::end(samplers)) {
                vector_Sampler_ptr::__Cr_push_back_T_7444b(samplers, sampler);
            }
        }
    }

    /// If |sampler| exists in the map, remove it and delete the SamplerList if
    /// |sampler| was the last sampler in the list.
    pub unsafe fn RemoveSampler(this: *mut Self, sampler: *mut Sampler) {
        rt::local!(atomic_guard, AtomicGuard);
        AtomicGuard::ctor(atomic_guard, &raw mut (*this).samplers_access_counter_, true);
        let _atomic_guard = rt::guard(atomic_guard);
        let thread_id = Sampler_PlatformData::vm_tid(Sampler::platform_data(sampler));
        let it = unordered_map_i32_vector_Sampler_ptr::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).sampler_map_,
            &raw const thread_id,
        );
        let samplers = &raw mut (*it.op_arrow()).second;
        erase::<Sampler>(samplers, &raw const sampler);
        if vector_Sampler_ptr::empty(samplers) {
            unordered_map_i32_vector_Sampler_ptr::__Cr_erase_T_d10a5(&raw mut (*this).sampler_map_, it);
        }
    }

    /// Take a sample for every sampler on the current thread. This function can
    /// return without taking samples if AddSampler or RemoveSampler are being
    /// concurrently called on any thread.
    pub unsafe fn DoSample(this: *mut Self, state: *const RegisterState) {
        rt::local!(atomic_guard, AtomicGuard);
        AtomicGuard::ctor(atomic_guard, &raw mut (*this).samplers_access_counter_, false);
        let _atomic_guard = rt::guard(atomic_guard);
        // TODO(petermarshall): Add stat counters for the bailouts here.
        if !AtomicGuard::is_success(atomic_guard) {
            return;
        }
        let thread_id = OS::GetCurrentThreadId();
        let it = unordered_map_i32_vector_Sampler_ptr::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).sampler_map_,
            &raw const thread_id,
        );
        if __Cr_op_eq_T_T_95895::<i32, vector_Sampler_ptr>(
            it,
            unordered_map_i32_vector_Sampler_ptr::end(&raw mut (*this).sampler_map_),
        ) {
            return;
        }
        let samplers = &raw mut (*it.op_arrow()).second;
        for sampler in rt::values(vector_Sampler_ptr::begin(samplers).__i_, vector_Sampler_ptr::end(samplers).__i_) {
            if !Sampler::ShouldRecordSample(sampler) {
                continue;
            }
            let isolate = Sampler::isolate(sampler);
            // We require a fully initialized and entered isolate.
            if isolate.is_null() || !Isolate::IsInUse(isolate) {
                continue;
            }
            ((**(sampler as *const *const Sampler_vtable)).SampleStack)(sampler, state);
        }
    }

    /// Get the lazily instantiated, global SamplerManager instance.
    pub unsafe fn instance() -> *mut Self {
        if SamplerManager_instance_instance_guard.begin() {
            LeakyObject::<Self, 48>::base_ctor_233_aba82(SamplerManager_instance_instance.p());
            SamplerManager_instance_instance_guard.end();
        }
        LeakyObject::<Self, 48>::base_get_79fc9(SamplerManager_instance_instance.p())
    }
}

pub static SamplerManager_instance_instance: rt::Global<LeakyObject<SamplerManager, 48>> = rt::Global::zeroed();

pub static SamplerManager_instance_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandler {
    pub _empty: u8,
}

impl SignalHandler {
    #[inline]
    pub unsafe fn IncreaseSamplerCount() {
        let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(SignalHandler_mutex_.p()),
        ));
        *SignalHandler_client_count_.p() = (*SignalHandler_client_count_.p()).wrapping_add(1);
        if *SignalHandler_client_count_.p() == 1 {
            Self::Install();
        }
    }

    #[inline]
    pub unsafe fn DecreaseSamplerCount() {
        let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(SignalHandler_mutex_.p()),
        ));
        // Wait (holding mutex_, so no new SIGPROF can be sent) until every
        // in-flight SIGPROF has finished HandleProfilerSignal(). This ensures no
        // handler still uses this sampler after Stop() returns, and that the old
        // handler is never restored while our SIGPROF is pending (SIG_DFL would
        // kill the process, https://crbug.com/573397777). Flushing via SIG_IGN is
        // not an option on macOS (https://crbug.com/575305420).
        while __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*SignalHandler_pending_signals_.p()).base.base,
            memory_order_acquire,
        ) > 0
        {
            OS::Sleep(TimeDelta::FromMicroseconds(1));
        }
        *SignalHandler_client_count_.p() = (*SignalHandler_client_count_.p()).wrapping_sub(1);
        if *SignalHandler_client_count_.p() == 0 {
            Self::Restore();
        }
    }

    #[inline]
    pub unsafe fn Installed() -> bool {
        // mutex_ will also be used in Sampler::DoSample to guard the state below.
        let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
            LazyRecursiveMutex::base_Pointer_b39cb(SignalHandler_mutex_.p()),
        ));
        *SignalHandler_signal_handler_installed_.p()
    }

    #[inline]
    pub unsafe fn SendProfilingSignal(
        thread: usize,
        signal_pending: *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    ) {
        // Only send SIGPROF if no signal is already in flight for this target
        // thread. This prevents the kernel from coalescing multiple SIGPROF signals
        // into one delivery, keeping pending_signals_ accurate. Because the caller
        // set record_sample_ with seq_cst beforehand and HandleProfilerSignal
        // clears signal_pending_on_thread with seq_cst before reading
        // record_sample_, an already in-flight signal is guaranteed to observe
        // record_sample_.
        let mut expected = false;
        if !__atomic_base_bool_0::compare_exchange_strong(
            signal_pending as *mut __atomic_base_bool_0,
            &raw mut expected,
            true,
            memory_order_seq_cst,
        ) {
            return;
        }
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            SignalHandler_pending_signals_.p() as *mut __Cr___atomic_base_b8bb1<i32>,
            1,
            memory_order_relaxed,
        );
        if pthread_kill(thread, 27) != 0 {
            if __atomic_base_bool_0::exchange(signal_pending as *mut __atomic_base_bool_0, false, memory_order_seq_cst)
            {
                __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
                    SignalHandler_pending_signals_.p() as *mut __Cr___atomic_base_b8bb1<i32>,
                    1,
                    memory_order_release,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn mutex() -> *mut RecursiveMutex { LazyRecursiveMutex::base_Pointer_b39cb(SignalHandler_mutex_.p()) }

    #[inline]
    pub unsafe fn Install() {
        rt::local!(sa, sigaction);
        *(*sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::HandleProfilerSignal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*sa).sa_mask);
        (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
        *SignalHandler_signal_handler_installed_.p() =
            rt::sigaction(27i32, sa as *const rt::c_void, SignalHandler_old_signal_handler_.p() as *mut rt::c_void)
                == 0;
    }

    #[inline]
    pub unsafe fn Restore() {
        if *SignalHandler_signal_handler_installed_.p() {
            // DecreaseSamplerCount() already drained pending_signals_ to 0 while
            // holding mutex_, so no SIGPROF is pending or mid-delivery when we
            // restore the previous signal handler.
            *SignalHandler_signal_handler_installed_.p() = false;
            rt::sigaction(
                27i32,
                SignalHandler_old_signal_handler_.p() as *const rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

pub static SignalHandler_mutex_: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

pub static SignalHandler_client_count_: rt::Global<i32> = rt::Global::new(0);

pub static SignalHandler_old_signal_handler_: rt::Global<sigaction> = rt::Global::zeroed();

pub static SignalHandler_signal_handler_installed_: rt::Global<bool> = rt::Global::new(false);

pub static SignalHandler_pending_signals_: rt::Global<atomic_i32> = rt::Global::zeroed();

impl SignalHandler {
    pub unsafe fn HandleProfilerSignal(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
        if signal != 27 {
            return;
        }
        let saved_errno = *__errno_location();
        // Clear signal_pending_on_thread with seq_cst *before* SamplerManager::
        // DoSample() consumes record_sample_ so that any concurrent Sampler::
        // DoSample() call that sets record_sample_ after DoSample() has checked this
        // sampler will see signal_pending_on_thread == false and send a new SIGPROF.
        let was_pending = __atomic_base_bool_0::exchange(
            signal_pending_on_thread.p() as *mut __atomic_base_bool_0,
            false,
            memory_order_seq_cst,
        );
        MemoryProtectionKey::SetDefaultPermissionsForAllKeysInSignalHandler(false);
        rt::local!(state, RegisterState);
        RegisterState::ctor(state);
        let _state = rt::guard(state);
        Self::FillRegisterState(context, state);
        SamplerManager::DoSample(SamplerManager::instance(), state);
        // Decrement pending_signals_ only after SamplerManager::DoSample() completes,
        // and only if this SIGPROF was sent by SendProfilingSignal() (guarded by
        // was_pending in case an external SIGPROF arrives).
        if was_pending {
            __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
                SignalHandler_pending_signals_.p() as *mut __Cr___atomic_base_b8bb1<i32>,
                1,
                memory_order_release,
            );
        }
        *__errno_location() = saved_errno;
    }

    pub unsafe fn FillRegisterState(context: *mut rt::c_void, state: *mut RegisterState) {
        // Extracting the sample from the context is extremely machine dependent.
        let ucontext = context as *mut ucontext_t;
        let mcontext = &raw mut (*ucontext).uc_mcontext;
        (*state).pc = (*mcontext).gregs[16] as usize as *mut rt::c_void;
        (*state).sp = (*mcontext).gregs[15] as usize as *mut rt::c_void;
        (*state).fp = (*mcontext).gregs[10] as usize as *mut rt::c_void;
    }
}

impl Sampler {
    /// Initialize sampler.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const Sampler_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_counting_samples_ = false;
        (*this).js_sample_count_ = 0;
        (*this).external_sample_count_ = 0;
        (*this).isolate_ = isolate;
        (*this).active_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).record_sample_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).data_ = make_unique_T_712::<Sampler_PlatformData>(Sampler_PlatformData::new());
        // Abseil's deadlock detection uses locks. If we end up taking a sample absl
        // internally holds this lock, we can end up deadlocking.
        SetMutexDeadlockDetectionMode(on_deadlock_cycle::kIgnore);
        // Abseil's Mutex contention path lazily calibrates the nominal CPU frequency
        // on first contention using a 1ms nanosleep loop. If SIGPROF signals arrive
        // at high frequency during that calibration, Linux's timer slack on relative
        // nanosleep restarts can cause the remaining sleep time to grow on every
        // EINTR, livelocking the thread. Trigger the one-time initialization before
        // sampling starts.
        NominalCPUFrequency();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Sampler_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_PlatformData::__Cr_dtor_e449d(&raw mut (*this).data_);
    }

    /// Start and stop sampler.
    pub unsafe fn Start(this: *mut Self) {
        Self::SetActive(this, true);
        SignalHandler::IncreaseSamplerCount();
        SamplerManager::AddSampler(SamplerManager::instance(), this);
    }

    pub unsafe fn Stop(this: *mut Self) {
        SamplerManager::RemoveSampler(SamplerManager::instance(), this);
        // Clear active_ before DecreaseSamplerCount() so that a concurrent
        // Sampler::DoSample() on this sampler cannot send a new SIGPROF even if
        // another active sampler keeps SignalHandler::Installed() true.
        Self::SetActive(this, false);
        SignalHandler::DecreaseSamplerCount();
    }

    pub unsafe fn DoSample(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(SignalHandler::mutex()));
        if !SignalHandler::Installed() || !Self::IsActive(this) {
            return;
        }
        Self::SetShouldRecordSample(this);
        SignalHandler::SendProfilingSignal(
            Sampler_PlatformData::vm_tself(Self::platform_data(this)),
            Sampler_PlatformData::signal_pending(Self::platform_data(this)),
        );
    }
}

// ----------------------------------------------------------------------------
// Sampler
//
// A sampler periodically samples the state of the VM and optionally
// (if used for profiling) the program counter and stack pointer for
// the thread that created it.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sampler_vtable {
    pub destroy: unsafe fn(*mut Sampler),
    pub delete: unsafe fn(*mut Sampler),
    pub SampleStack: unsafe fn(*mut Sampler, *const RegisterState),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sampler {
    pub vptr: *const rt::Table,
    /// Counts stack samples taken in various VM states.
    pub is_counting_samples_: bool,
    pub js_sample_count_: u32,
    pub external_sample_count_: u32,
    pub isolate_: *mut Isolate,
    pub active_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub record_sample_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    /// Platform specific data.
    pub data_: unique_ptr_PlatformData,
}

pub static Sampler_VTABLE: rt::Const<(rt::VTable<Sampler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Sampler_vtable {
        destroy: Sampler::dtor,
        delete: |p0| unsafe {
            Sampler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: |p0, p1| rt::pure_virtual(),
    },
},));

impl Sampler {
    pub const kMaxFramesCountLog2: i32 = 8;

    pub const kMaxFramesCount: u32 = (1 << Self::kMaxFramesCountLog2) - 1;

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    /// Whether the sampler is running (start has been called).
    #[inline]
    pub unsafe fn IsActive(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(&raw const (*this).active_.base, memory_order_relaxed)
    }

    /// Returns true and consumes the pending sample bit if a sample should be
    /// dispatched to this sampler. Uses seq_cst to pair with
    /// signal_pending_on_thread in sampler.cc so that clearing the per-thread
    /// pending-signal flag in the signal handler is ordered before checking
    /// record_sample_.
    #[inline]
    pub unsafe fn ShouldRecordSample(this: *mut Self) -> bool {
        __atomic_base_bool_0::exchange(&raw mut (*this).record_sample_.base, false, memory_order_seq_cst)
    }

    /// Used in tests to make sure that stack sampling is performed.
    #[inline]
    pub unsafe fn js_sample_count(this: *const Self) -> u32 { (*this).js_sample_count_ }

    #[inline]
    pub unsafe fn external_sample_count(this: *const Self) -> u32 { (*this).external_sample_count_ }

    #[inline]
    pub unsafe fn StartCountingSamples(this: *mut Self) {
        (*this).js_sample_count_ = 0;
        (*this).external_sample_count_ = 0;
        (*this).is_counting_samples_ = true;
    }

    #[inline]
    pub unsafe fn platform_data(this: *const Self) -> *mut Sampler_PlatformData { (*this).data_.get() }

    #[inline]
    pub unsafe fn SetActive(this: *mut Self, value: bool) {
        __atomic_base_bool_0::store(&raw mut (*this).active_.base, value, memory_order_relaxed);
    }

    /// Uses seq_cst to pair with signal_pending_on_thread in sampler.cc so that
    /// setting record_sample_ in Sampler::DoSample() is ordered before checking
    /// whether a SIGPROF is already in flight for the target thread.
    #[inline]
    pub unsafe fn SetShouldRecordSample(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).record_sample_.base, true, memory_order_seq_cst);
    }
}

/// A helper that uses an std::atomic_bool to create a lock that is obtained on
/// construction and released on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicGuard {
    pub atomic_: *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub is_success_: bool,
}

impl rt::Destroy for AtomicGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicGuard) { AtomicGuard::dtor(this) }
}

/// SamplerManager keeps a list of Samplers per thread, and allows the caller to
/// take a sample for every Sampler on the current thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerManager {
    pub sampler_map_: unordered_map_i32_vector_Sampler_ptr,
    pub samplers_access_counter_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

impl SamplerManager {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sampler_map_: unordered_map_i32_vector_Sampler_ptr::new(),
            samplers_access_counter_: __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false),
        }
    }
}
