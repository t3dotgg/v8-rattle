// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libsampler/signals-and-mutexes-unittest.cc

use crate::imports::{pthread_kill, pthread_self, sigemptyset};
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::lib::__tree::{__tree_const_iterator_usize_1501, op_ne___tree_const_iterator_usize_1501_ref};
use crate::src::copies::lib::set::set_usize;
use crate::src::execution::isolate::Isolate;
use crate::test_::unittests::copies::lib::__functional::function::__Cr_function_fn_af1d5;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_05ca, make_unique_MutexTestThread_c765, unique_ptr_92ef, unique_ptr_MutexTestThread,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_unique_ptr_MutexTestThread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn HandleProfilerSignal(signal: i32, p2: *mut siginfo_t, p3: *mut rt::c_void) {
    let _cmp = CmpEQImpl_i32_i32(27, signal);
    rt::check!(_cmp, V8_Fatal, c"27 == signal");
}

pub static old_signal_handler: rt::Global<sigaction> = rt::Global::zeroed();

pub unsafe fn InstallSignalHandler() {
    rt::large!(sa, sigaction);
    *(*sa).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(HandleProfilerSignal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    sigemptyset(&raw mut (*sa).sa_mask);
    (*sa).sa_flags = 0x10000000 | 4 | 0x08000000;
    let _cmp =
        CmpEQImpl_i32_i32(0, rt::sigaction(27i32, sa as *const rt::c_void, old_signal_handler.p() as *mut rt::c_void));
    rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, &sa, &old_signal_handler)");
}

pub unsafe fn RestoreSignalHandler() {
    rt::sigaction(27i32, old_signal_handler.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_vtable {
    pub destroy: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test),
    pub delete: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test),
    pub SetUp: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test),
    pub TearDown: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test),
    pub TestBody: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test),
    pub Setup: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SignalAndMutexTest_SignalsPlusMutexes_Test_VTABLE: rt::Const<(
    rt::VTable<SignalAndMutexTest_SignalsPlusMutexes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalAndMutexTest_SignalsPlusMutexes_Test_vtable {
        destroy: SignalAndMutexTest_SignalsPlusMutexes_Test::dtor,
        delete: |p0| unsafe {
            SignalAndMutexTest_SignalsPlusMutexes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SignalAndMutexTest_SignalsPlusMutexes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SignalAndMutexTest_SignalsPlusMutexes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SignalAndMutexTest_SignalsPlusMutexes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 10us * 10000 = 100ms
        // Keep a set of all currently running threads. This is filled by the threads
        // themselves, because we need to get their pthread id.
        let mut threads_mutex = rt::room!(Mutex);
        Mutex::ctor(&raw mut threads_mutex);
        let _threads_mutex = rt::guard(&raw mut threads_mutex);
        let mut threads_to_sample = rt::room!(set_usize);
        set_usize::ctor(&raw mut threads_to_sample);
        let _threads_to_sample = rt::guard(&raw mut threads_to_sample);
        let SendSignalToThreads = SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51 {
            threads_mutex: &raw mut threads_mutex,
            threads_to_sample: &raw mut threads_to_sample,
        };
        let mut AddThreadToSample = SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57 {
            threads_mutex: &raw mut threads_mutex,
            threads_to_sample: &raw mut threads_to_sample,
        };
        let mut RemoveThreadToSample = SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61 {
            threads_mutex: &raw mut threads_mutex,
            threads_to_sample: &raw mut threads_to_sample,
        };
        // The sampling threads periodically sends a SIGPROF to all running threads.
        // These threads repeatedly lock and unlock a shared mutex, both in shared and
        // exclusive mode. This should not deadlock.
        let mut remaining_samples =
            atomic_usize::new_usize(SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kNumSamples);
        rt::large!(mutexes, [Mutex; 1024]);
        rt::construct_array(mutexes as *mut Mutex, 1024usize, |e_1| Mutex::ctor(e_1));
        let _mutexes = rt::guard(mutexes);
        InstallSignalHandler();
        let rng = Isolate::random_number_generator(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        // First start the mutex threads, then the sampling thread.
        let mut threads = rt::room!(vector_unique_ptr_MutexTestThread);
        vector_unique_ptr_MutexTestThread::ctor(&raw mut threads, 4);
        let _threads = rt::guard(&raw mut threads);
        for thread in rt::each(
            vector_unique_ptr_MutexTestThread::begin(&raw mut threads).__i_,
            vector_unique_ptr_MutexTestThread::end(&raw mut threads).__i_,
        ) {
            unique_ptr_MutexTestThread::op_assign(
                thread,
                &mut rt::scoped(make_unique_MutexTestThread_c765(
                    mutexes,
                    &raw mut remaining_samples,
                    RandomNumberGenerator::NextInt64(rng),
                    &raw mut AddThreadToSample,
                    &raw mut RemoveThreadToSample,
                ))
                .0,
            );
            rt::check!(Thread::Start((*thread).op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        }
        rt::large!(sampling_thread, SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread);
        {
            rt::large_temp!(t_2, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_07e66(t_2.p(), SendSignalToThreads);
            SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread::ctor(
                sampling_thread,
                &raw mut remaining_samples,
                t_2.live(),
            );
        }
        let _sampling_thread = rt::guard(sampling_thread);
        rt::check!(Thread::Start(sampling_thread as *mut Thread), V8_Fatal, c"sampling_thread.Start()");
        // Wait for the sampling thread to be done. The mutex threads should finish
        // shortly after.
        Thread::Join(sampling_thread as *mut Thread);
        for thread in rt::each(
            vector_unique_ptr_MutexTestThread::begin(&raw mut threads).__i_,
            vector_unique_ptr_MutexTestThread::end(&raw mut threads).__i_,
        ) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
        RestoreSignalHandler();
    }
}

pub static SignalAndMutexTest_SignalsPlusMutexes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SignalAndMutexTest_SignalsPlusMutexes_Test_test_info_() {
    *SignalAndMutexTest_SignalsPlusMutexes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_92ef);
        string::ctor_0(t_1.p(), c"SignalAndMutexTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignalsPlusMutexes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/signals-and-mutexes-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_92ef::release({
                *t_4.p() = make_unique_05ca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SignalAndMutexTest_SignalsPlusMutexes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kNumMutexes: i32 = 1024;

// 10us * 10000 = 100ms
pub const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kSleepBetweenSamples: TimeDelta =
    TimeDelta { delta_: 10 };

pub const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kNumSamples: usize = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51 {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut set_usize,
}

impl SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_51 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        let mut begin_1 = set_usize::begin((*this).threads_to_sample);
        let end_1 = set_usize::end((*this).threads_to_sample);
        while op_ne___tree_const_iterator_usize_1501_ref(begin_1, end_1) {
            let tid = *__tree_const_iterator_usize_1501::op_deref(&raw const begin_1);
            pthread_kill(tid, 27);
            __tree_const_iterator_usize_1501::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57 {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut set_usize,
}

impl SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_57 {
    #[inline]
    pub unsafe fn call(this: *const Self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        rt::check!(
            set_usize::__Cr_insert_usize_ref_aaf95((*this).threads_to_sample, &raw const tid).second,
            V8_Fatal,
            c"threads_to_sample.insert(tid).second"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61 {
    pub threads_mutex: *mut Mutex,
    pub threads_to_sample: *mut set_usize,
}

impl SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_Lambda_61 {
    #[inline]
    pub unsafe fn call(this: *const Self, tid: usize) {
        let _guard = rt::scoped(MutexGuard::new((*this).threads_mutex));
        let _cmp = CmpEQImpl_i32_usize(1, set_usize::erase((*this).threads_to_sample, &raw const tid));
        rt::check!(_cmp, V8_Fatal, c"1 == threads_to_sample.erase(tid)");
    }
}

// The sampling threads periodically sends a SIGPROF to all running threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread {
    pub base: Thread,
    pub remaining_samples_: *mut atomic_usize,
    pub send_signal_to_threads_: __Cr_function_fn_d0930,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_vtable {
    pub destroy: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread),
    pub delete: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread),
    pub Run: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread),
    pub Dispatch: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread),
}

impl rt::Destroy for SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread) {
        SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread::dtor(this)
    }
}

pub static SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_VTABLE: rt::Const<(
    rt::VTable<SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_vtable {
        destroy: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread::dtor,
        delete: |p0| unsafe {
            SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_VTABLE.0.0.slots
                as *const rt::Table;
        __Cr_function_fn_d0930::dtor(&raw mut (*this).send_signal_to_threads_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        remaining_samples: *mut atomic_usize,
        send_signal_to_threads: *mut __Cr_function_fn_d0930,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"SamplingThread".as_ptr(), 0));
        (*this).base.vptr =
            &raw const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_SamplingThread_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).remaining_samples_ = remaining_samples;
        (*this).send_signal_to_threads_ =
            __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(send_signal_to_threads);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while __atomic_base_usize_1::fetch_sub(
            (*this).remaining_samples_ as *mut __atomic_base_usize_1,
            1,
            memory_order_relaxed,
        ) > 1
        {
            __Cr_function_fn_d0930::call(&raw const (*this).send_signal_to_threads_);
            OS::Sleep(SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kSleepBetweenSamples);
        }
    }
}

// These threads repeatedly lock and unlock a shared mutex, both in shared and
// exclusive mode. This should not deadlock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread {
    pub base: Thread,
    pub mutexes_: *mut Mutex,
    pub remaining_samples_: *mut atomic_usize,
    pub rng_: RandomNumberGenerator,
    pub add_thread_to_sample_: __Cr_function_fn_af1d5,
    pub remove_thread_to_sample_: __Cr_function_fn_af1d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_vtable {
    pub destroy: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread),
    pub delete: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread),
    pub Run: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread),
    pub Dispatch: unsafe fn(*mut SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread),
}

pub static SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_VTABLE: rt::Const<(
    rt::VTable<SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_vtable {
        destroy: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread::dtor,
        delete: |p0| unsafe {
            SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_VTABLE.0.0.slots
                as *const rt::Table;
        __Cr_function_fn_af1d5::dtor(&raw mut (*this).remove_thread_to_sample_);
        __Cr_function_fn_af1d5::dtor(&raw mut (*this).add_thread_to_sample_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mutexes: *mut Mutex,
        remaining_samples: *mut atomic_usize,
        rng_seed: isize,
        add_thread_to_sample: *mut __Cr_function_fn_af1d5,
        remove_thread_to_sample: *mut __Cr_function_fn_af1d5,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"SharedMutexTestThread".as_ptr(), 0));
        (*this).base.vptr =
            &raw const SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_MutexTestThread_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).mutexes_ = mutexes;
        (*this).remaining_samples_ = remaining_samples;
        RandomNumberGenerator::ctor_isize(&raw mut (*this).rng_, rng_seed);
        (*this).add_thread_to_sample_ = __Cr_function_fn_af1d5::new_function_fn_ref(add_thread_to_sample);
        (*this).remove_thread_to_sample_ = __Cr_function_fn_af1d5::new_function_fn_ref(remove_thread_to_sample);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        __Cr_function_fn_af1d5::call(&raw const (*this).add_thread_to_sample_, pthread_self());
        while __atomic_base_usize_0::load(&raw const (*(*this).remaining_samples_).base.base, memory_order_relaxed) > 0
        {
            let idx = RandomNumberGenerator::NextInt_i32(
                &raw mut (*this).rng_,
                SignalAndMutexTest_SignalsPlusMutexes_Test_TestBody_kNumMutexes,
            ) as usize;
            let mutex: *mut Mutex = (*this).mutexes_.add(idx);
            let _guard = rt::scoped(MutexGuard::new(mutex));
        }
        __Cr_function_fn_af1d5::call(&raw const (*this).remove_thread_to_sample_, pthread_self());
    }
}
