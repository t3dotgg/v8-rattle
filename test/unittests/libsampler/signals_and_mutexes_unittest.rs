// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libsampler/signals-and-mutexes-unittest.cc

use std::ptr;
use crate::imports::{pthread_kill, pthread_self, sigemptyset};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::{__policy_storage, function, function_6};
use crate::lib::memory::{Delete, UniquePtrSignalAndMutexTestSignalsPlusMutexesTest, allocator, make_unique, unique_ptr};
use crate::lib::set::SetUsizeAllocator;
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::type_traits::{CallWithArgs, Call_2};
use crate::lib::vector::VectorMutexTestThread;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::execution::isolate::Isolate;
use crate::test_::unittests::copies::lib::memory::make_unique_mutex_test_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn handle_profiler_signal(signal: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
    check_eq!(27, signal, c"27 == signal");
}

pub static OLD_SIGNAL_HANDLER: rt::Global<sigaction> = rt::Global::zeroed();

pub unsafe fn install_signal_handler() {
    rt::local!(sa, sigaction);
    *(*sa).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(handle_profiler_signal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(&raw mut (*sa).sa_mask);
    (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
    check_eq!(
        0,
        rt::sigaction(27i32, sa as *const rt::c_void, OLD_SIGNAL_HANDLER.p() as *mut rt::c_void),
        c"0 == sigaction(27, &sa, &old_signal_handler)"
    );
}

pub unsafe fn restore_signal_handler() {
    rt::sigaction(27i32, OLD_SIGNAL_HANDLER.p() as *const rt::c_void, ptr::null_mut::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTest {
    pub base: TestWithContext,
}

impl SignalAndMutexTestSignalsPlusMutexesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // 10us * 10000 = 100ms
        // Keep a set of all currently running threads. This is filled by the threads
        // themselves, because we need to get their pthread id.
        rt::object!(threads_mutex = Mutex::construct());
        rt::object!(threads_to_sample = SetUsizeAllocator::construct());
        let send_signal_to_threads =
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3 { threads_mutex, threads_to_sample };
        let mut add_thread_to_sample =
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure { threads_mutex, threads_to_sample };
        let mut remove_thread_to_sample =
            SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 { threads_mutex, threads_to_sample };
        // The sampling threads periodically sends a SIGPROF to all running threads.
        // These threads repeatedly lock and unlock a shared mutex, both in shared and
        // exclusive mode. This should not deadlock.
        let mut remaining_samples = atomic::<usize, AtomicBaseTrue<usize>>::from_value(NUM_SAMPLES);
        rt::local!(mutexes, [Mutex; 1024]);
        rt::construct_array(mutexes as *mut Mutex, rt::len(mutexes), |e_1| Mutex::construct(e_1));
        let _mutexes = rt::guard(mutexes);
        install_signal_handler();
        let rng = Isolate::random_number_generator(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        // First start the mutex threads, then the sampling thread.
        rt::scoped!(VectorMutexTestThread, threads = VectorMutexTestThread::with_n(4));
        for thread in rt::each(
            VectorMutexTestThread::begin_mut(&raw mut threads).__i,
            VectorMutexTestThread::end_mut(&raw mut threads).__i,
        ) {
            unique_ptr::assign_move::<(), (), ()>(
                thread,
                &mut rt::scoped(make_unique_mutex_test_thread(
                    mutexes,
                    &raw mut remaining_samples,
                    RandomNumberGenerator::next_int64(rng),
                    &raw mut add_thread_to_sample,
                    &raw mut remove_thread_to_sample,
                ))
                .0,
            );
            check!(Thread::start((*thread).arrow() as *mut Thread), c"thread->Start()");
        }
        rt::local!(sampling_thread, TestBodySamplingThread);
        {
            rt::temp!(t, function_6);
            function_6::construct(t.p(), send_signal_to_threads);
            TestBodySamplingThread::construct(sampling_thread, &raw mut remaining_samples, t.live());
        }
        let _sampling_thread = rt::guard(sampling_thread);
        check!(Thread::start(sampling_thread as *mut Thread), c"sampling_thread.Start()");
        // Wait for the sampling thread to be done. The mutex threads should finish
        // shortly after.
        Thread::join(sampling_thread as *mut Thread);
        for thread in rt::each(
            VectorMutexTestThread::begin_mut(&raw mut threads).__i,
            VectorMutexTestThread::end_mut(&raw mut threads).__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
        restore_signal_handler();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"SignalAndMutexTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SignalsPlusMutexes".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 40)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(), 40), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(), 40), UniquePtrSignalAndMutexTestSignalsPlusMutexesTest::release(&mut rt::scoped(make_unique::<_, UniquePtrSignalAndMutexTestSignalsPlusMutexesTest>(TestFactoryImpl::<SignalAndMutexTestSignalsPlusMutexesTest>::new_signal_and_mutex_test_signals_plus_mutexes_test())).0) as *mut TestFactoryBase)
    };
}

pub const NUM_MUTEXES: i32 = 1024;

/// 10us * 10000 = 100ms
pub const SLEEP_BETWEEN_SAMPLES: TimeDelta = TimeDelta { delta: 10 };

pub const NUM_SAMPLES: usize = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3 {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut SetUsizeAllocator,
}

impl SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        let mut begin = SetUsizeAllocator::begin_mut((*this).threads_to_sample);
        let end = SetUsizeAllocator::end_mut((*this).threads_to_sample);
        while ne_tree_const_iterator(begin, end) {
            let tid = *__tree_const_iterator::deref::<usize>(&raw const begin);
            pthread_kill(tid, 27);
            __tree_const_iterator::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut SetUsizeAllocator,
}

impl SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        check!(
            SetUsizeAllocator::insert_copy_3((*this).threads_to_sample, &raw const tid).second,
            c"threads_to_sample.insert(tid).second"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut SetUsizeAllocator,
}

impl SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        let _cmp = cmp_eq_impl_i32_usize(
            1,
            SetUsizeAllocator::erase_value::<__tree_node<usize, usize>, allocator<__tree_node<usize, usize>>>(
                (*this).threads_to_sample,
                &raw const tid,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == threads_to_sample.erase(tid)");
    }
}

/// The sampling threads periodically sends a SIGPROF to all running threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodySamplingThread {
    pub base: Thread,
    pub remaining_samples: *mut atomic<usize, AtomicBaseTrue<usize>>,
    pub send_signal_to_threads: function_6,
}

impl TestBodySamplingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TEST_BODY_SAMPLING_THREAD_VTABLE);
        function_6::destroy(&raw mut (*this).send_signal_to_threads);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        remaining_samples: *mut atomic<usize, AtomicBaseTrue<usize>>,
        send_signal_to_threads: *mut function_6,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"SamplingThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(TEST_BODY_SAMPLING_THREAD_VTABLE);
        (*this).remaining_samples = remaining_samples;
        (*this).send_signal_to_threads = function_6::new_move(send_signal_to_threads);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::dcheck!(
            0 < __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*(*this).remaining_samples).base.base,
                MEMORY_ORDER_RELAXED
            )
        );
        while AtomicBaseTrue::fetch_sub(
            (*this).remaining_samples as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_RELAXED,
        ) > 1
        {
            function_6::call(&raw const (*this).send_signal_to_threads);
            OS::sleep(SLEEP_BETWEEN_SAMPLES);
        }
        rt::dcheck!(
            0 == __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*(*this).remaining_samples).base.base,
                MEMORY_ORDER_RELAXED
            )
        );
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
    unsafe fn destroy(this: *mut TestBodySamplingThread) { TestBodySamplingThread::destroy(this) }
}

pub static TEST_BODY_SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodySamplingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestBodySamplingThreadVtable {
            destroy: TestBodySamplingThread::destroy,
            delete: |p0| unsafe {
                TestBodySamplingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TestBodySamplingThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// These threads repeatedly lock and unlock a shared mutex, both in shared and
/// exclusive mode. This should not deadlock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexTestThread {
    pub base: Thread,
    pub mutexes: *mut Mutex,
    pub remaining_samples: *mut atomic<usize, AtomicBaseTrue<usize>>,
    pub rng: RandomNumberGenerator,
    pub add_thread_to_sample: function<*const __policy_storage, usize>,
    pub remove_thread_to_sample: function<*const __policy_storage, usize>,
}

impl MutexTestThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MutexTestThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MUTEX_TEST_THREAD_VTABLE);
        function::destroy(&raw mut (*this).remove_thread_to_sample);
        function::destroy(&raw mut (*this).add_thread_to_sample);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mutexes: *mut Mutex,
        remaining_samples: *mut atomic<usize, AtomicBaseTrue<usize>>,
        rng_seed: isize,
        add_thread_to_sample: *mut function<*const __policy_storage, usize>,
        remove_thread_to_sample: *mut function<*const __policy_storage, usize>,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"SharedMutexTestThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(MUTEX_TEST_THREAD_VTABLE);
        (*this).mutexes = mutexes;
        (*this).remaining_samples = remaining_samples;
        RandomNumberGenerator::construct_with_seed(&raw mut (*this).rng, rng_seed);
        (*this).add_thread_to_sample = function::new_copy(add_thread_to_sample);
        (*this).remove_thread_to_sample = function::new_copy(remove_thread_to_sample);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        function::call_2(&raw const (*this).add_thread_to_sample, pthread_self());
        while __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*(*this).remaining_samples).base.base,
            MEMORY_ORDER_RELAXED,
        ) > 0
        {
            let idx = RandomNumberGenerator::next_int_with_max(&raw mut (*this).rng, NUM_MUTEXES) as usize;
            let mutex = (*this).mutexes.add(idx);
            let _guard = rt::scoped(MutexGuard::new(mutex));
        }
        function::call_2(&raw const (*this).remove_thread_to_sample, pthread_self());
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
        destroy: MutexTestThread::destroy,
        delete: |p0| unsafe {
            MutexTestThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MutexTestThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl SignalAndMutexTestSignalsPlusMutexesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(SIGNAL_AND_MUTEX_TEST_SIGNALS_PLUS_MUTEXES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
        destroy: SignalAndMutexTestSignalsPlusMutexesTest::destroy,
        delete: |p0| unsafe {
            SignalAndMutexTestSignalsPlusMutexesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SignalAndMutexTestSignalsPlusMutexesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_3 as Call_2: call(this: *const Self) = Self::call);
rt::forward!(SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure as CallWithArgs<usize, ()>: call(this: *const Self, tid: usize) = Self::call);
rt::forward!(SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 as CallWithArgs<usize, ()>: call(this: *const Self, tid: usize) = Self::call);
rt::forward!(MutexTestThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
