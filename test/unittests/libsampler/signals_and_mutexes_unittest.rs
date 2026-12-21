// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libsampler/signals-and-mutexes-unittest.cc

use std::ptr;
use crate::imports::{pthread_kill, pthread_self, sigemptyset};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::{__policy_storage, function, function_6};
use crate::lib::memory::{UniquePtrSignalAndMutexTestSignalsPlusMutexesTest, allocator, make_unique};
use crate::lib::set::SetUsizeAllocator;
use crate::lib::string::string;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::vector::VectorMutexTestThread;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{check, check_eq, check_eq_2};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::test_::unittests::copies::lib::memory::make_unique_with_args_mutex_test_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn handle_profiler_signal_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    handle_profiler_signal(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn handle_profiler_signal(signal: i32, p2: Ptr<siginfo_t>, p3: Ptr<rt::c_void>) {
    check_eq!(27, signal, c"27 == signal");
}

pub static OLD_SIGNAL_HANDLER: rt::Global<sigaction> = rt::Global::zeroed();

pub unsafe fn install_signal_handler() {
    rt::local!(sa, sigaction);
    *sa.__sigaction_handler.sa_sigaction().m() =
        rt::c_callback(Some(handle_profiler_signal_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(sa.sa_mask.p().raw());
    sa.m().sa_flags = 0x10000000 | 4 | 0x08000000;
    check_eq!(
        0,
        rt::sigaction(27i32, sa.raw() as *mut rt::c_void, OLD_SIGNAL_HANDLER.p().raw() as *mut rt::c_void),
        c"0 == sigaction(27, &sa, &old_signal_handler)"
    );
}

pub unsafe fn restore_signal_handler() {
    rt::sigaction(27i32, OLD_SIGNAL_HANDLER.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTest {
    pub base: TestWithContext,
}

rt::derives!(SignalAndMutexTestSignalsPlusMutexesTest, base: TestWithContext);

impl SignalAndMutexTestSignalsPlusMutexesTest {
    pub unsafe fn test_body(&self) {
        // 10us * 10000 = 100ms
        // Keep a set of all currently running threads. This is filled by the threads
        // themselves, because we need to get their pthread id.
        rt::object!(threads_mutex = Mutex::construct());
        rt::object!(threads_to_sample = SetUsizeAllocator::construct());
        let send_signal_to_threads = move || {
            let _guard = rt::scoped(MutexGuard::new(threads_mutex));
            let begin = threads_to_sample.begin_mut();
            let end = threads_to_sample.end_mut();
            while ne_tree_const_iterator(begin, end) {
                let tid = *begin.deref();
                pthread_kill(tid, 27);
                begin.inc();
            }
        };
        let mut add_thread_to_sample =
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure { threads_mutex, threads_to_sample };
        let mut remove_thread_to_sample =
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 { threads_mutex, threads_to_sample };
        // The sampling threads periodically sends a SIGPROF to all running threads.
        // These threads repeatedly lock and unlock a shared mutex, both in shared and
        // exclusive mode. This should not deadlock.
        let mut remaining_samples = atomic::<usize, __atomic_base<usize>>::from_value(NUM_SAMPLES);
        rt::local!(mutexes, [Mutex; 1024]);
        rt::construct_array(mutexes.cast::<Mutex>(), rt::len(mutexes), |e_1| e_1.construct());
        let _mutexes = rt::guard(mutexes);
        install_signal_handler();
        let rng = TestWithIsolate::i_isolate(self).random_number_generator();
        // First start the mutex threads, then the sampling thread.
        rt::scoped!(VectorMutexTestThread, threads = VectorMutexTestThread::with_n(4));
        for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
            thread.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_mutex_test_thread(
                    mutexes,
                    remaining_samples.p(),
                    rng.next_int64(),
                    add_thread_to_sample.p(),
                    remove_thread_to_sample.p(),
                ))
                .0,
            ));
            check!(thread.start(), c"thread->Start()");
        }
        rt::object!(
            sampling_thread = TestBodySamplingThread::construct(
                remaining_samples.p(),
                Ptr::to(&mut rt::scoped::<function_6>(rt::function!(send_signal_to_threads())).0)
            )
        );
        check!(sampling_thread.start(), c"sampling_thread.Start()");
        // Wait for the sampling thread to be done. The mutex threads should finish
        // shortly after.
        sampling_thread.join();
        for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
            thread.join();
        }
        restore_signal_handler();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SignalAndMutexTest".p(), rt::zeroed!(allocator<i8>))).0), c"SignalsPlusMutexes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".p(), 40), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSignalAndMutexTestSignalsPlusMutexesTest>(TestFactoryImpl::<SignalAndMutexTestSignalsPlusMutexesTest>::new_signal_and_mutex_test_signals_plus_mutexes_test())).0).release().cast())
    };
}

pub const NUM_MUTEXES: i32 = 1024;

/// 10us * 10000 = 100ms
pub const SLEEP_BETWEEN_SAMPLES: TimeDelta = TimeDelta { delta: 10 };

pub const NUM_SAMPLES: usize = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure {
    pub threads_mutex: Ptr<Mutex>,
    pub threads_to_sample: Ptr<SetUsizeAllocator>,
}

impl SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.threads_mutex));
        check!(self.threads_to_sample.insert_copy_2(tid.p()).second, c"threads_to_sample.insert(tid).second");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 {
    pub threads_mutex: Ptr<Mutex>,
    pub threads_to_sample: Ptr<SetUsizeAllocator>,
}

impl SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.threads_mutex));
        check_eq_2!(
            1,
            self.threads_to_sample.erase_value::<__tree_node<usize, usize>>(tid.p()),
            c"1 == threads_to_sample.erase(tid)"
        );
    }
}

/// The sampling threads periodically sends a SIGPROF to all running threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodySamplingThread {
    pub base: Thread,
    pub remaining_samples: Ptr<atomic<usize, __atomic_base<usize>>>,
    pub send_signal_to_threads: function_6,
}

rt::derives!(TestBodySamplingThread, base: Thread);

impl TestBodySamplingThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_BODY_SAMPLING_THREAD_VTABLE));
        self.send_signal_to_threads.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        remaining_samples: Ptr<atomic<usize, __atomic_base<usize>>>,
        send_signal_to_threads: Ptr<function_6>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"SamplingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TEST_BODY_SAMPLING_THREAD_VTABLE));
        self.m().remaining_samples = remaining_samples;
        self.m().send_signal_to_threads = function_6::new_move(send_signal_to_threads);
    }

    #[inline]
    pub unsafe fn run(&self) {
        // DCHECK_LT(0, remaining_samples->load(std::memory_order_relaxed));
        while self.remaining_samples.fetch_sub(1, MEMORY_ORDER_RELAXED) > 1 {
            self.send_signal_to_threads.call();
            OS::sleep(SLEEP_BETWEEN_SAMPLES);
        }
        // DCHECK_EQ(0, remaining_samples->load(std::memory_order_relaxed));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodySamplingThreadVtable {
    pub destroy: unsafe fn(*mut TestBodySamplingThread),
    pub delete: unsafe fn(*mut TestBodySamplingThread),
    pub run: unsafe fn(*mut TestBodySamplingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TestBodySamplingThread),
    pub dispatch: unsafe fn(*mut TestBodySamplingThread),
}

impl rt::Destroy for TestBodySamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodySamplingThread) { TestBodySamplingThread::destroy(&*this) }
}

pub static TEST_BODY_SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodySamplingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestBodySamplingThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

/// These threads repeatedly lock and unlock a shared mutex, both in shared and
/// exclusive mode. This should not deadlock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexTestThread {
    pub base: Thread,
    pub mutexes: Ptr<Mutex>,
    pub remaining_samples: Ptr<atomic<usize, __atomic_base<usize>>>,
    pub rng: RandomNumberGenerator,
    pub add_thread_to_sample: function<*const __policy_storage, usize>,
    pub remove_thread_to_sample: function<*const __policy_storage, usize>,
}

rt::derives!(MutexTestThread, base: Thread);

impl MutexTestThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MutexTestThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MUTEX_TEST_THREAD_VTABLE));
        self.remove_thread_to_sample.destroy();
        self.add_thread_to_sample.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mutexes: Ptr<Mutex>,
        remaining_samples: Ptr<atomic<usize, __atomic_base<usize>>>,
        rng_seed: isize,
        add_thread_to_sample: Ptr<function<*const __policy_storage, usize>>,
        remove_thread_to_sample: Ptr<function<*const __policy_storage, usize>>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"SharedMutexTestThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(MUTEX_TEST_THREAD_VTABLE));
        self.m().mutexes = mutexes;
        self.m().remaining_samples = remaining_samples;
        self.rng.construct_with_seed(rng_seed);
        self.m().add_thread_to_sample = function::new_copy(add_thread_to_sample);
        self.m().remove_thread_to_sample = function::new_copy(remove_thread_to_sample);
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.add_thread_to_sample.call(pthread_self());
        while self.remaining_samples.load(MEMORY_ORDER_RELAXED) > 0 {
            let idx = self.rng.next_int_with_max(NUM_MUTEXES) as usize;
            let mutex = self.mutexes.add(idx);
            let _guard = rt::scoped(MutexGuard::new(mutex));
        }
        self.remove_thread_to_sample.call(pthread_self());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexTestThreadVtable {
    pub destroy: unsafe fn(*mut MutexTestThread),
    pub delete: unsafe fn(*mut MutexTestThread),
    pub run: unsafe fn(*mut MutexTestThread),
    pub notify_started_and_dispatch: unsafe fn(*mut MutexTestThread),
    pub dispatch: unsafe fn(*mut MutexTestThread),
}

pub static MUTEX_TEST_THREAD_VTABLE: rt::Const<(rt::VTable<MutexTestThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MutexTestThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

impl SignalAndMutexTestSignalsPlusMutexesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SIGNAL_AND_MUTEX_TEST_SIGNALS_PLUS_MUTEXES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestVtable {
    pub destroy: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest),
    pub delete: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest),
    pub set_up: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest),
    pub tear_down: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest),
    pub test_body: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest),
    pub setup: unsafe fn(*mut SignalAndMutexTestSignalsPlusMutexesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIGNAL_AND_MUTEX_TEST_SIGNALS_PLUS_MUTEXES_TEST_VTABLE: rt::Const<(
    rt::VTable<SignalAndMutexTestSignalsPlusMutexesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SignalAndMutexTestSignalsPlusMutexesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
