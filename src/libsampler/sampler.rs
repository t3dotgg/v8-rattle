// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libsampler/sampler.cc, src/libsampler/sampler.h

use crate::imports::{
    __errno_location, nominal_cpu_frequency, pthread_kill, pthread_self, set_mutex_deadlock_detection_mode, sigemptyset,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_maybe::New;
use crate::include::v8_unwinder::RegisterState;
use crate::lib::absl::synchronization::mutex::on_deadlock_cycle;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST,
    __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::unordered_map::{UnorderedMapSampler, eq};
use crate::lib::vector::{erase, vector};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::{REG_RBP, REG_RIP, REG_RSP, ucontext_t};
use crate::src::base::lazy_instance::{LazyRecursiveMutex, LeakyObject};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;

// ----------------------------------------------------------------------------
// Sampler
//
// A sampler periodically samples the state of the VM and optionally
// (if used for profiling) the program counter and stack pointer for
// the thread that created it.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sampler {
    pub vptr: *const rt::Table,
    /// Counts stack samples taken in various VM states.
    pub is_counting_samples: bool,
    pub js_sample_count: u32,
    pub external_sample_count: u32,
    pub isolate: *mut Isolate,
    pub active: AtomicBool,
    pub record_sample: AtomicBool,
    /// Platform specific data.
    pub data: unique_ptr<SamplerPlatformData, default_delete<SamplerPlatformData>>,
}

impl Sampler {
    pub const MAX_FRAMES_COUNT_LOG2: i32 = 8;

    pub const MAX_FRAMES_COUNT: u32 = (1 << Self::MAX_FRAMES_COUNT_LOG2) - 1;

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SamplerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    /// Performs stack sampling.
    /// Clients should override this method in order to do something on samples,
    /// for example buffer samples in a queue.
    #[inline(always)]
    pub unsafe fn sample_stack(this: *mut Self, regs: *const RegisterState) {
        ((**(this as *const *const SamplerVtable)).sample_stack)(this, regs)
    }

    /// Whether the sampler is running (start has been called).
    #[inline]
    pub unsafe fn is_active(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(&raw const (*this).active.base, MEMORY_ORDER_RELAXED)
    }

    /// Returns true and consumes the pending sample bit if a sample should be
    /// dispatched to this sampler. Uses seq_cst to pair with
    /// signal_pending_on_thread in sampler.cc so that clearing the per-thread
    /// pending-signal flag in the signal handler is ordered before checking
    /// record_sample.
    #[inline]
    pub unsafe fn should_record_sample(this: *mut Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &raw mut (*this).record_sample.base,
            false,
            MEMORY_ORDER_SEQ_CST,
        )
    }

    /// Used in tests to make sure that stack sampling is performed.
    #[inline]
    pub unsafe fn js_sample_count(this: *const Self) -> u32 { (*this).js_sample_count }

    #[inline]
    pub unsafe fn external_sample_count(this: *const Self) -> u32 { (*this).external_sample_count }

    #[inline]
    pub unsafe fn start_counting_samples(this: *mut Self) {
        (*this).js_sample_count = 0;
        (*this).external_sample_count = 0;
        (*this).is_counting_samples = true;
    }

    #[inline]
    pub unsafe fn platform_data(this: *const Self) -> *mut SamplerPlatformData { (*this).data.get() }

    #[inline]
    pub unsafe fn set_active(this: *mut Self, value: bool) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).active.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Uses seq_cst to pair with signal_pending_on_thread in sampler.cc so that
    /// setting record_sample in Sampler::do_sample() is ordered before checking
    /// whether a SIGPROF is already in flight for the target thread.
    #[inline]
    pub unsafe fn set_should_record_sample(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).record_sample.base,
            true,
            MEMORY_ORDER_SEQ_CST,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerVtable {
    pub destroy: unsafe fn(*mut Sampler),
    pub delete: unsafe fn(*mut Sampler),
    pub sample_stack: unsafe fn(*mut Sampler, *const RegisterState),
}

pub static SAMPLER_VTABLE: rt::Const<(rt::VTable<SamplerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerVtable {
        destroy: Sampler::destroy,
        delete: |p0| unsafe {
            Sampler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(Sampler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// A helper that uses an std::atomic_bool to create a lock that is obtained on
/// construction and released on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicGuard {
    pub atomic: *mut AtomicBool,
    pub is_success: bool,
}

impl rt::Destroy for AtomicGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicGuard) { AtomicGuard::destroy(this) }
}

/// SamplerManager keeps a list of Samplers per thread, and allows the caller to
/// take a sample for every Sampler on the current thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerManager {
    pub sampler_map: UnorderedMapSampler,
    pub samplers_access_counter: AtomicBool,
}

impl SamplerManager {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { sampler_map: UnorderedMapSampler::new(), samplers_access_counter: AtomicBool::from_d(false) }
    }
}

rt::forward!(SamplerManager as New: new() -> Self = Self::new);

impl AtomicGuard {
    /// Attempt to obtain the lock represented by |atomic|. |is_blocking|
    /// determines whether we will block to obtain the lock, or only make one
    /// attempt to gain the lock and then stop. If we fail to gain the lock,
    /// is_success will be false.
    pub unsafe fn construct(this: *mut Self, atomic: *mut AtomicBool, is_blocking: bool) {
        (*this).atomic = atomic;
        (*this).is_success = false;
        loop {
            let mut expected = false;
            // We have to use the strong version here for the case where is_blocking
            // is false, and we will only attempt the exchange once.
            (*this).is_success = __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
                atomic as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                &raw mut expected,
                true,
                MEMORY_ORDER_SEQ_CST,
            );
            if !(is_blocking && !(*this).is_success) {
                break;
            }
        }
    }

    /// Releases the lock represented by atomic, if it is held by this guard.
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).is_success {
            return;
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            (*this).atomic as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            false,
            MEMORY_ORDER_SEQ_CST,
        );
    }

    /// Whether the lock was successfully obtained in the constructor. This will
    /// always be true if is_blocking was true.
    pub unsafe fn is_success(this: *const Self) -> bool { (*this).is_success }
}

/// Tracks whether a SIGPROF sent by Sampler::do_sample() is currently in flight
/// for this target thread. Standard SIGPROF signals do not queue in the kernel:
/// multiple pthread_kill(tid, SIGPROF) calls to the same thread (e.g., from
/// back-to-back do_sample() calls or multiple Samplers attached to the same
/// thread) before handle_profiler_signal runs coalesce into a single signal
/// delivery. Tracking pending state per target thread ensures at most one
/// in-flight SIGPROF per thread and a strict 1-to-1 match between
/// pending_signals increments and handle_profiler_signal deliveries.
///
/// Sampler::PlatformData() is constructed on the target VM thread and captures
/// the address of this thread_local variable so that:
/// 1. The sampler thread can access the target thread's flag via
///    platform_data()->signal_pending().
/// 2. HandleProfilerSignal (running on the target thread) can access
///    signal_pending_on_thread directly without locking or lazy TLS
///    initialization inside the signal handler.
rt::thread_local! { pub static SIGNAL_PENDING_ON_THREAD: AtomicBool; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerPlatformData {
    pub vm_tid: i32,
    pub vm_tself: usize,
    pub signal_pending: *mut AtomicBool,
}

impl SamplerPlatformData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vm_tid: OS::get_current_thread_id(),
            vm_tself: pthread_self(),
            signal_pending: SIGNAL_PENDING_ON_THREAD.p(),
        }
    }

    #[inline]
    pub unsafe fn vm_tid(this: *const Self) -> i32 { (*this).vm_tid }

    #[inline]
    pub unsafe fn vm_tself(this: *const Self) -> usize { (*this).vm_tself }

    #[inline]
    pub unsafe fn signal_pending(this: *const Self) -> *mut AtomicBool { (*this).signal_pending }
}

impl SamplerManager {
    /// Add |sampler| to the map if it is not already present.
    pub unsafe fn add_sampler(this: *mut Self, sampler: *mut Sampler) {
        rt::object!(atomic_guard = AtomicGuard::construct(&raw mut (*this).samplers_access_counter, true));
        let mut thread_id = SamplerPlatformData::vm_tid(Sampler::platform_data(sampler));
        let it = UnorderedMapSampler::find_mut(&raw mut (*this).sampler_map, &raw const thread_id);
        if eq::<i32, vector<*mut Sampler, allocator<*mut Sampler>>>(
            it,
            UnorderedMapSampler::end_mut(&raw mut (*this).sampler_map),
        ) {
            rt::scoped!(
                vector<*mut Sampler, allocator<*mut Sampler>>,
                samplers = vector::<*mut Sampler, allocator<*mut Sampler>>::new()
            );
            vector::<*mut Sampler, allocator<*mut Sampler>>::push_back_copy(&raw mut samplers, sampler);
            UnorderedMapSampler::emplace::<
                *mut i32,
                *mut vector<*mut Sampler, allocator<*mut Sampler>>,
                *mut i32,
                vector<*mut Sampler, allocator<*mut Sampler>>,
                *mut i32,
                *mut vector<*mut Sampler, allocator<*mut Sampler>>,
            >(&raw mut (*this).sampler_map, &raw mut thread_id, &raw mut samplers);
        } else {
            let mut samplers = &raw mut (*it.arrow()).second;
            let sampler_it = find_wrap_iter::<*mut *mut Sampler, *mut Sampler>(
                vector::<*mut Sampler, allocator<*mut Sampler>>::begin_mut(samplers),
                vector::<*mut Sampler, allocator<*mut Sampler>>::end_mut(samplers),
                &raw const sampler,
            );
            if eq_wrap_iter::<*mut Sampler>(
                sampler_it,
                vector::<*mut Sampler, allocator<*mut Sampler>>::end_mut(samplers),
            ) {
                vector::<*mut Sampler, allocator<*mut Sampler>>::push_back_copy(samplers, sampler);
            }
        }
    }

    /// If |sampler| exists in the map, remove it and delete the SamplerList if
    /// |sampler| was the last sampler in the list.
    pub unsafe fn remove_sampler(this: *mut Self, sampler: *mut Sampler) {
        rt::object!(atomic_guard = AtomicGuard::construct(&raw mut (*this).samplers_access_counter, true));
        let thread_id = SamplerPlatformData::vm_tid(Sampler::platform_data(sampler));
        let it = UnorderedMapSampler::find_mut(&raw mut (*this).sampler_map, &raw const thread_id);
        let samplers = &raw mut (*it.arrow()).second;
        erase::<Sampler>(samplers, &raw const sampler);
        if vector::<*mut Sampler, allocator<*mut Sampler>>::empty(samplers) {
            UnorderedMapSampler::erase(&raw mut (*this).sampler_map, it);
        }
    }

    /// Take a sample for every sampler on the current thread. This function can
    /// return without taking samples if add_sampler or remove_sampler are being
    /// concurrently called on any thread.
    pub unsafe fn do_sample(this: *mut Self, state: *const RegisterState) {
        rt::object!(atomic_guard = AtomicGuard::construct(&raw mut (*this).samplers_access_counter, false));
        // TODO(petermarshall): Add stat counters for the bailouts here.
        if !AtomicGuard::is_success(atomic_guard) {
            return;
        }
        let thread_id = OS::get_current_thread_id();
        let it = UnorderedMapSampler::find_mut(&raw mut (*this).sampler_map, &raw const thread_id);
        if eq::<i32, vector<*mut Sampler, allocator<*mut Sampler>>>(
            it,
            UnorderedMapSampler::end_mut(&raw mut (*this).sampler_map),
        ) {
            return;
        }
        let samplers = &raw mut (*it.arrow()).second;
        for sampler in rt::values(
            vector::<*mut Sampler, allocator<*mut Sampler>>::begin_mut(samplers).__i,
            vector::<*mut Sampler, allocator<*mut Sampler>>::end_mut(samplers).__i,
        ) {
            if !Sampler::should_record_sample(sampler) {
                continue;
            }
            let isolate = Sampler::isolate(sampler);
            // We require a fully initialized and entered isolate.
            if isolate.is_null() || !Isolate::is_in_use(isolate) {
                continue;
            }
            Sampler::sample_stack(sampler, state);
        }
    }

    /// Get the lazily instantiated, global SamplerManager instance.
    pub unsafe fn instance() -> *mut Self {
        if INSTANCE_INSTANCE_GUARD.begin() {
            LeakyObject::<Self>::construct_3(INSTANCE_INSTANCE.p());
            INSTANCE_INSTANCE_GUARD.end();
        }
        LeakyObject::<Self>::get(INSTANCE_INSTANCE.p())
    }
}

pub static INSTANCE_INSTANCE: rt::Global<LeakyObject<SamplerManager>> = rt::Global::zeroed();

pub static INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandler {
    pub _empty: u8,
}

impl SignalHandler {
    #[inline]
    pub unsafe fn increase_sampler_count() {
        let _lock_guard =
            rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(SIGNAL_HANDLER_MUTEX.p())));
        *CLIENT_COUNT.p() = (*CLIENT_COUNT.p()).wrapping_add(1);
        if *CLIENT_COUNT.p() == 1 {
            Self::install();
        }
    }

    #[inline]
    pub unsafe fn decrease_sampler_count() {
        let _lock_guard =
            rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(SIGNAL_HANDLER_MUTEX.p())));
        // Wait (holding mutex, so no new SIGPROF can be sent) until every
        // in-flight SIGPROF has finished handle_profiler_signal(). This ensures no
        // handler still uses this sampler after stop() returns, and that the old
        // handler is never restored while our SIGPROF is pending (SIG_DFL would
        // kill the process, https://crbug.com/573397777). Flushing via SIG_IGN is
        // not an option on macOS (https://crbug.com/575305420).
        while __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*PENDING_SIGNALS.p()).base.base,
            MEMORY_ORDER_ACQUIRE,
        ) > 0
        {
            OS::sleep(TimeDelta::from_microseconds(1));
        }
        *CLIENT_COUNT.p() = (*CLIENT_COUNT.p()).wrapping_sub(1);
        if *CLIENT_COUNT.p() == 0 {
            Self::restore();
        }
    }

    #[inline]
    pub unsafe fn installed() -> bool {
        // mutex will also be used in Sampler::do_sample to guard the state below.
        let _lock_guard =
            rt::scoped(RecursiveMutexGuard::new(LazyRecursiveMutex::pointer::<16>(SIGNAL_HANDLER_MUTEX.p())));
        *SIGNAL_HANDLER_INSTALLED.p()
    }

    #[inline]
    pub unsafe fn send_profiling_signal(thread: usize, signal_pending: *mut AtomicBool) {
        // Only send SIGPROF if no signal is already in flight for this target
        // thread. This prevents the kernel from coalescing multiple SIGPROF signals
        // into one delivery, keeping pending_signals accurate. Because the caller
        // set record_sample with seq_cst beforehand and handle_profiler_signal
        // clears signal_pending_on_thread with seq_cst before reading
        // record_sample, an already in-flight signal is guaranteed to observe
        // record_sample.
        let mut expected = false;
        if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            signal_pending as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            &raw mut expected,
            true,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        AtomicBaseTrue::<i32>::fetch_add(PENDING_SIGNALS.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_RELAXED);
        if pthread_kill(thread, 27) != 0 {
            if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                signal_pending as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                false,
                MEMORY_ORDER_SEQ_CST,
            ) {
                AtomicBaseTrue::<i32>::fetch_sub(
                    PENDING_SIGNALS.p() as *mut AtomicBaseTrue<i32>,
                    1,
                    MEMORY_ORDER_RELEASE,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn mutex() -> *mut RecursiveMutex { LazyRecursiveMutex::pointer::<16>(SIGNAL_HANDLER_MUTEX.p()) }

    #[inline]
    pub unsafe fn install() {
        rt::local!(sa, sigaction);
        *(*sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::handle_profiler_signal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*sa).sa_mask);
        (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
        *SIGNAL_HANDLER_INSTALLED.p() =
            rt::sigaction(27i32, sa as *const rt::c_void, OLD_SIGNAL_HANDLER.p() as *mut rt::c_void) == 0;
    }

    #[inline]
    pub unsafe fn restore() {
        if *SIGNAL_HANDLER_INSTALLED.p() {
            // decrease_sampler_count() already drained pending_signals to 0 while
            // holding mutex, so no SIGPROF is pending or mid-delivery when we
            // restore the previous signal handler.
            *SIGNAL_HANDLER_INSTALLED.p() = false;
            rt::sigaction(27i32, OLD_SIGNAL_HANDLER.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

pub static SIGNAL_HANDLER_MUTEX: rt::Global<LazyRecursiveMutex> = rt::Global::zeroed();

pub static CLIENT_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static OLD_SIGNAL_HANDLER: rt::Global<sigaction> = rt::Global::zeroed();

pub static SIGNAL_HANDLER_INSTALLED: rt::Global<bool> = rt::Global::new(false);

pub static PENDING_SIGNALS: rt::Global<atomic<i32, AtomicBaseTrue<i32>>> = rt::Global::zeroed();

impl SignalHandler {
    pub unsafe fn handle_profiler_signal(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
        if signal != 27 {
            return;
        }
        let saved_errno = *__errno_location();
        // Clear signal_pending_on_thread with seq_cst *before* SamplerManager::
        // do_sample() consumes record_sample so that any concurrent Sampler::
        // do_sample() call that sets record_sample after do_sample() has checked this
        // sampler will see signal_pending_on_thread == false and send a new SIGPROF.
        let was_pending = __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            SIGNAL_PENDING_ON_THREAD.p() as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            false,
            MEMORY_ORDER_SEQ_CST,
        );
        MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(false);
        rt::object!(state = RegisterState::construct());
        Self::fill_register_state(context, state);
        SamplerManager::do_sample(SamplerManager::instance(), state);
        // Decrement pending_signals only after SamplerManager::do_sample() completes,
        // and only if this SIGPROF was sent by send_profiling_signal() (guarded by
        // was_pending in case an external SIGPROF arrives).
        if was_pending {
            AtomicBaseTrue::<i32>::fetch_sub(PENDING_SIGNALS.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_RELEASE);
        }
        *__errno_location() = saved_errno;
    }

    pub unsafe fn fill_register_state(context: *mut rt::c_void, state: *mut RegisterState) {
        // Extracting the sample from the context is extremely machine dependent.
        let ucontext = context as *mut ucontext_t;
        let mcontext = &raw mut (*ucontext).uc_mcontext;
        (*state).pc = (*mcontext).gregs[REG_RIP as usize] as usize as *mut rt::c_void;
        (*state).sp = (*mcontext).gregs[REG_RSP as usize] as usize as *mut rt::c_void;
        (*state).fp = (*mcontext).gregs[REG_RBP as usize] as usize as *mut rt::c_void;
    }
}

impl Sampler {
    /// Initialize sampler.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = rt::table!(SAMPLER_VTABLE);
        (*this).is_counting_samples = false;
        (*this).js_sample_count = 0;
        (*this).external_sample_count = 0;
        (*this).isolate = isolate;
        (*this).active = AtomicBool::from_d(false);
        (*this).record_sample = AtomicBool::from_d(false);
        (*this).data = make_unique::<
            SamplerPlatformData,
            unique_ptr<SamplerPlatformData, default_delete<SamplerPlatformData>>,
        >(SamplerPlatformData::new());
        // Abseil's deadlock detection uses locks. If we end up taking a sample absl
        // internally holds this lock, we can end up deadlocking.
        set_mutex_deadlock_detection_mode(on_deadlock_cycle::IGNORE);
        // Abseil's Mutex contention path lazily calibrates the nominal CPU frequency
        // on first contention using a 1ms nanosleep loop. If SIGPROF signals arrive
        // at high frequency during that calibration, Linux's timer slack on relative
        // nanosleep restarts can cause the remaining sleep time to grow on every
        // EINTR, livelocking the thread. Trigger the one-time initialization before
        // sampling starts.
        nominal_cpu_frequency();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(SAMPLER_VTABLE);
        unique_ptr::<SamplerPlatformData, default_delete<SamplerPlatformData>>::destroy_3(&raw mut (*this).data);
    }

    /// Start and stop sampler.
    pub unsafe fn start(this: *mut Self) {
        Self::set_active(this, true);
        SignalHandler::increase_sampler_count();
        SamplerManager::add_sampler(SamplerManager::instance(), this);
    }

    pub unsafe fn stop(this: *mut Self) {
        SamplerManager::remove_sampler(SamplerManager::instance(), this);
        // Clear active before decrease_sampler_count() so that a concurrent
        // Sampler::do_sample() on this sampler cannot send a new SIGPROF even if
        // another active sampler keeps SignalHandler::installed() true.
        Self::set_active(this, false);
        SignalHandler::decrease_sampler_count();
    }

    pub unsafe fn do_sample(this: *mut Self) {
        let _lock_guard = rt::scoped(RecursiveMutexGuard::new(SignalHandler::mutex()));
        if !SignalHandler::installed() || !Self::is_active(this) {
            return;
        }
        Self::set_should_record_sample(this);
        SignalHandler::send_profiling_signal(
            SamplerPlatformData::vm_tself(Self::platform_data(this)),
            SamplerPlatformData::signal_pending(Self::platform_data(this)),
        );
    }
}
