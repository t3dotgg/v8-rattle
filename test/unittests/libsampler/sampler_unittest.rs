// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
// Tests of sampler functionalities.
//
// From test/unittests/libsampler/sampler-unittest.cc

use crate::imports::{pthread_sigmask, sigaddset, sigemptyset};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_unwinder::{RegisterState, SampleInfo, StateTag, is_external};
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseBool, atomic};
use crate::lib::memory::{
    UniquePtrCountingSampler, UniquePtrSamplerTestAtomicGuardGetBlockingSuccessTest,
    UniquePtrSamplerTestAtomicGuardGetNonBlockingSuccessTest, UniquePtrSamplerTestLibSamplerCollectSampleTest,
    UniquePtrSamplerTestRestorePreviousSignalHandlerOnStopTest, UniquePtrSamplerTestSamplerManagerAddRemoveSamplerTest,
    UniquePtrSamplerTestSamplerManagerDoesNotReAddTest,
    UniquePtrSamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest, UniquePtrTestSampler, allocator, make_unique,
    make_unique_isolate,
};
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_fn, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::baseline::baseline_batch_compiler::Construct;
use crate::src::libsampler::sampler::{AtomicGuard, Sampler, SamplerManager};
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_fn;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplingThread {
    pub base: Thread,
    pub sampler: *mut Sampler,
}

impl TestSamplingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    pub const SAMPLER_THREAD_STACK_SIZE: i32 = 64 * 1024;

    #[inline]
    pub unsafe fn construct(this: *mut Self, sampler: *mut Sampler) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"TestSamplingThread".as_ptr(), Self::SAMPLER_THREAD_STACK_SIZE),
        );
        (*this).base.vptr = &raw const TEST_SAMPLING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sampler = sampler;
    }

    /// Implement Thread::Run().
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while Sampler::is_active((*this).sampler) {
            Sampler::do_sample((*this).sampler);
            OS::sleep(TimeDelta::from_milliseconds(1));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplingThreadVtable {
    pub destroy: unsafe fn(*mut TestSamplingThread),
    pub delete: unsafe fn(*mut TestSamplingThread),
    pub run: unsafe fn(*mut TestSamplingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TestSamplingThread),
    pub dispatch: unsafe fn(*mut TestSamplingThread),
}

impl rt::Destroy for TestSamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSamplingThread) { TestSamplingThread::destroy(this) }
}

pub static TEST_SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<TestSamplingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestSamplingThreadVtable {
            destroy: TestSamplingThread::destroy,
            delete: |p0| unsafe {
                TestSamplingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TestSamplingThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampler {
    pub base: Sampler,
}

impl TestSampler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Sampler::destroy(this as *mut Sampler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Sampler::construct(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const TEST_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sample_stack(this: *mut Self, regs: *const RegisterState) {
        rt::local!(frames, [*mut rt::c_void; Sampler::MAX_FRAMES_COUNT as usize]);
        let mut sample_info = rt::room!(SampleInfo);
        Isolate::get_stack_sample(
            Sampler::isolate(this as *const Sampler),
            regs,
            frames as *mut *mut rt::c_void,
            Sampler::MAX_FRAMES_COUNT as usize,
            &raw mut sample_info,
        );
        if (*this).base.is_counting_samples {
            if matches!(sample_info.vm_state, StateTag::JS) {
                (*this).base.js_sample_count = (*this).base.js_sample_count.wrapping_add(1);
            }
            if is_external(sample_info.vm_state) {
                (*this).base.external_sample_count = (*this).base.external_sample_count.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplerVtable {
    pub destroy: unsafe fn(*mut TestSampler),
    pub delete: unsafe fn(*mut TestSampler),
    pub sample_stack: unsafe fn(*mut TestSampler, *const RegisterState),
}

pub static TEST_SAMPLER_VTABLE: rt::Const<(rt::VTable<TestSamplerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestSamplerVtable {
        destroy: TestSampler::destroy,
        delete: |p0| unsafe {
            TestSampler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: TestSampler::sample_stack,
    },
},));

impl Construct<Isolate> for TestSampler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { TestSampler::construct(this, isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestApiCallbacks {
    pub _empty: u8,
}

impl TestApiCallbacks {
    #[inline]
    pub unsafe fn getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

    pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn setter(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {}

    pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

pub unsafe fn run_sampler(
    env: Local<Context>,
    function: Local<Function>,
    argv: *mut Local<Value>,
    argc: i32,
    min_js_samples: u32,
    min_external_samples: u32,
) {
    // Allocate the sampler on the heap rather than on the stack: when hardware
    // sandboxing is enabled, the main thread's stack is tagged with
    // extension_pkey, which is made read-only inside the SIGPROF signal
    // handler.
    rt::scoped!(UniquePtrTestSampler, sampler = make_unique_isolate::<Isolate, TestSampler>(Isolate::get_current()));
    rt::object!(thread = TestSamplingThread::construct(sampler.get() as *mut Sampler));
    Sampler::start(sampler.arrow() as *mut Sampler);
    Sampler::start_counting_samples(sampler.arrow() as *mut Sampler);
    Thread::start_synchronously(thread as *mut Thread);
    loop {
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const function),
            env,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env))),
            argc,
            argv,
        ));
        if !(Sampler::js_sample_count(sampler.arrow() as *const Sampler) < min_js_samples
            || Sampler::external_sample_count(sampler.arrow() as *const Sampler) < min_external_samples)
        {
            break;
        }
    }
    Sampler::stop(sampler.arrow() as *mut Sampler);
    Thread::join(thread as *mut Thread);
}

pub static SAMPLER_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr());

pub unsafe fn get_function(env: Local<Context>, name: *const i8) -> Local<Function> {
    MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            Isolate::get_current(),
            name,
            NewStringType::Normal,
            -1,
        ))),
    ))
    .as_function()
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_API_CALLBACKS_TAG: u16 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestLibSamplerCollectSampleTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestLibSamplerCollectSampleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let func_template = FunctionTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let instance_template =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const func_template));
        let mut accessors = rt::room!(TestApiCallbacks);
        let data = External::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut accessors as *mut rt::c_void,
            TEST_API_CALLBACKS_TAG,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const instance_template) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
            Some(TestApiCallbacks::getter_plain),
            Some(TestApiCallbacks::setter_plain),
            Local::<Data>::from_local_external(data),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const func_template),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&raw const func),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"instance".as_ptr(),
            )),
            Local::<Value>::from_local_object(instance),
        ));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            *SAMPLER_TEST_SOURCE.p(),
        );
        let function = get_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            c"start".as_ptr(),
        );
        let repeat_count: i32 = 100;
        let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            repeat_count,
        ))];
        run_sampler(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            function,
            &raw mut args as *mut Local<Value>,
            arraysize_2!(args),
            100,
            100,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestLibSamplerCollectSampleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LibSamplerCollectSample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrSamplerTestLibSamplerCollectSampleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestLibSamplerCollectSampleTest>>(TestFactoryImplVtable::<SamplerTestLibSamplerCollectSampleTest>::new_sampler_test_lib_sampler_collect_sample_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestLibSamplerCollectSampleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_LIB_SAMPLER_COLLECT_SAMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestLibSamplerCollectSampleTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest),
    pub delete: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest),
    pub set_up: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest),
    pub tear_down: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest),
    pub test_body: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest),
    pub setup: unsafe fn(*mut SamplerTestLibSamplerCollectSampleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_LIB_SAMPLER_COLLECT_SAMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestLibSamplerCollectSampleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestLibSamplerCollectSampleTestVtable {
        destroy: SamplerTestLibSamplerCollectSampleTest::destroy,
        delete: |p0| unsafe {
            SamplerTestLibSamplerCollectSampleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestLibSamplerCollectSampleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingSampler {
    pub base: Sampler,
    pub sample_count: i32,
}

impl CountingSampler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Sampler::destroy(this as *mut Sampler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Sampler::construct(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const COUNTING_SAMPLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).sample_count = 0;
    }

    #[inline]
    pub unsafe fn sample_stack(this: *mut Self, regs: *const RegisterState) {
        (*this).sample_count = (*this).sample_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn sample_count(this: *mut Self) -> i32 { (*this).sample_count }

    #[inline]
    pub unsafe fn set_active(this: *mut Self, active: bool) { Sampler::set_active(this as *mut Sampler, active); }

    #[inline]
    pub unsafe fn set_should_record_sample(this: *mut Self) { Sampler::set_should_record_sample(this as *mut Sampler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingSamplerVtable {
    pub destroy: unsafe fn(*mut CountingSampler),
    pub delete: unsafe fn(*mut CountingSampler),
    pub sample_stack: unsafe fn(*mut CountingSampler, *const RegisterState),
}

impl rt::Destroy for CountingSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CountingSampler) { CountingSampler::destroy(this) }
}

pub static COUNTING_SAMPLER_VTABLE: rt::Const<(rt::VTable<CountingSamplerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CountingSamplerVtable {
        destroy: CountingSampler::destroy,
        delete: |p0| unsafe {
            CountingSampler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sample_stack: CountingSampler::sample_stack,
    },
},));

impl Construct<Isolate> for CountingSampler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { CountingSampler::construct(this, isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerAddRemoveSamplerTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestSamplerManagerAddRemoveSamplerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let manager = SamplerManager::instance();
        rt::object!(
            sampler1 = CountingSampler::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        check_eq!(0, CountingSampler::sample_count(sampler1), c"0 == sampler1.sample_count()");
        SamplerManager::add_sampler(manager, sampler1 as *mut Sampler);
        rt::object!(state = RegisterState::construct());
        SamplerManager::do_sample(manager, state);
        check_eq!(1, CountingSampler::sample_count(sampler1), c"1 == sampler1.sample_count()");
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        SamplerManager::remove_sampler(manager, sampler1 as *mut Sampler);
        CountingSampler::set_active(sampler1, false);
        SamplerManager::do_sample(manager, state);
        check_eq!(1, CountingSampler::sample_count(sampler1), c"1 == sampler1.sample_count()");
    }
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_sampler_manager_add_remove_sampler_test_test_info() {
    *SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestSamplerManagerAddRemoveSamplerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SamplerManager_AddRemoveSampler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrSamplerTestSamplerManagerAddRemoveSamplerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestSamplerManagerAddRemoveSamplerTest>>(TestFactoryImplVtable::<SamplerTestSamplerManagerAddRemoveSamplerTest>::new_sampler_test_sampler_manager_add_remove_sampler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestSamplerManagerAddRemoveSamplerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerAddRemoveSamplerTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest),
    pub delete: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest),
    pub set_up: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest),
    pub tear_down: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest),
    pub test_body: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest),
    pub setup: unsafe fn(*mut SamplerTestSamplerManagerAddRemoveSamplerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestSamplerManagerAddRemoveSamplerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestSamplerManagerAddRemoveSamplerTestVtable {
        destroy: SamplerTestSamplerManagerAddRemoveSamplerTest::destroy,
        delete: |p0| unsafe {
            SamplerTestSamplerManagerAddRemoveSamplerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestSamplerManagerAddRemoveSamplerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerDoesNotReAddTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestSamplerManagerDoesNotReAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Add the same sampler twice, but check we only get one sample for it.
        let manager = SamplerManager::instance();
        rt::object!(
            sampler1 = CountingSampler::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        SamplerManager::add_sampler(manager, sampler1 as *mut Sampler);
        SamplerManager::add_sampler(manager, sampler1 as *mut Sampler);
        rt::object!(state = RegisterState::construct());
        SamplerManager::do_sample(manager, state);
        check_eq!(1, CountingSampler::sample_count(sampler1), c"1 == sampler1.sample_count()");
        SamplerManager::remove_sampler(manager, sampler1 as *mut Sampler);
        CountingSampler::set_active(sampler1, false);
    }
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_sampler_manager_does_not_re_add_test_test_info() {
    *SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestSamplerManagerDoesNotReAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SamplerManager_DoesNotReAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            UniquePtrSamplerTestSamplerManagerDoesNotReAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestSamplerManagerDoesNotReAddTest>>(TestFactoryImplVtable::<SamplerTestSamplerManagerDoesNotReAddTest>::new_sampler_test_sampler_manager_does_not_re_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestSamplerManagerDoesNotReAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerDoesNotReAddTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest),
    pub delete: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest),
    pub set_up: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest),
    pub tear_down: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest),
    pub test_body: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest),
    pub setup: unsafe fn(*mut SamplerTestSamplerManagerDoesNotReAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestSamplerManagerDoesNotReAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestSamplerManagerDoesNotReAddTestVtable {
        destroy: SamplerTestSamplerManagerDoesNotReAddTest::destroy,
        delete: |p0| unsafe {
            SamplerTestSamplerManagerDoesNotReAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestSamplerManagerDoesNotReAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut atomic = atomic::<bool, AtomicBaseBool>::from_d(false);
        {
            rt::object!(guard = AtomicGuard::construct(&raw mut atomic, false));
            check!(AtomicGuard::is_success(guard), c"guard.is_success()");
            rt::object!(guard2 = AtomicGuard::construct(&raw mut atomic, false));
            check!(!AtomicGuard::is_success(guard2), c"!guard2.is_success()");
        }
        rt::object!(guard = AtomicGuard::construct(&raw mut atomic, false));
        check!(AtomicGuard::is_success(guard), c"guard.is_success()");
    }
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_atomic_guard_get_non_blocking_success_test_test_info() {
    *SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestAtomicGuardGetNonBlockingSuccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtomicGuard_GetNonBlockingSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrSamplerTestAtomicGuardGetNonBlockingSuccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestAtomicGuardGetNonBlockingSuccessTest>>(TestFactoryImplVtable::<SamplerTestAtomicGuardGetNonBlockingSuccessTest>::new_sampler_test_atomic_guard_get_non_blocking_success_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetNonBlockingSuccessTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest),
    pub delete: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest),
    pub set_up: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest),
    pub tear_down: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest),
    pub test_body: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest),
    pub setup: unsafe fn(*mut SamplerTestAtomicGuardGetNonBlockingSuccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestAtomicGuardGetNonBlockingSuccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestAtomicGuardGetNonBlockingSuccessTestVtable {
        destroy: SamplerTestAtomicGuardGetNonBlockingSuccessTest::destroy,
        delete: |p0| unsafe {
            SamplerTestAtomicGuardGetNonBlockingSuccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestAtomicGuardGetNonBlockingSuccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetBlockingSuccessTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestAtomicGuardGetBlockingSuccessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut atomic = atomic::<bool, AtomicBaseBool>::from_d(false);
        {
            rt::object!(guard = AtomicGuard::construct(&raw mut atomic, true));
            check!(AtomicGuard::is_success(guard), c"guard.is_success()");
            rt::object!(guard2 = AtomicGuard::construct(&raw mut atomic, false));
            check!(!AtomicGuard::is_success(guard2), c"!guard2.is_success()");
        }
        rt::object!(guard = AtomicGuard::construct(&raw mut atomic, true));
        check!(AtomicGuard::is_success(guard), c"guard.is_success()");
    }
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_atomic_guard_get_blocking_success_test_test_info() {
    *SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestAtomicGuardGetBlockingSuccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtomicGuard_GetBlockingSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            UniquePtrSamplerTestAtomicGuardGetBlockingSuccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestAtomicGuardGetBlockingSuccessTest>>(TestFactoryImplVtable::<SamplerTestAtomicGuardGetBlockingSuccessTest>::new_sampler_test_atomic_guard_get_blocking_success_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestAtomicGuardGetBlockingSuccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetBlockingSuccessTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest),
    pub delete: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest),
    pub set_up: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest),
    pub tear_down: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest),
    pub test_body: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest),
    pub setup: unsafe fn(*mut SamplerTestAtomicGuardGetBlockingSuccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestAtomicGuardGetBlockingSuccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestAtomicGuardGetBlockingSuccessTestVtable {
        destroy: SamplerTestAtomicGuardGetBlockingSuccessTest::destroy,
        delete: |p0| unsafe {
            SamplerTestAtomicGuardGetBlockingSuccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestAtomicGuardGetBlockingSuccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(old_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), old_sa as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &old_sa)"
        );
        for _ in 0..100i32 {
            // Allocate the sampler on the heap rather than on the stack: when hardware
            // sandboxing is enabled, the main thread's stack is tagged with
            // extension_pkey, which is made read-only inside the SIGPROF signal
            // handler.
            rt::scoped!(
                UniquePtrCountingSampler,
                sampler = make_unique_isolate::<Isolate, CountingSampler>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            Sampler::start(sampler.arrow() as *mut Sampler);
            rt::object!(thread = SampleAndStopThread::construct(sampler.get() as *mut Sampler));
            check!(Thread::start(thread as *mut Thread), c"thread.Start()");
            Thread::join(thread as *mut Thread);
            rt::local!(current_sa, sigaction);
            check_eq!(
                0,
                rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), current_sa as *mut rt::c_void),
                c"0 == sigaction(27, nullptr, &current_sa)"
            );
            check_eq!(
                (*old_sa).sa_flags & 4,
                (*current_sa).sa_flags & 4,
                c"old_sa.sa_flags & 4 == current_sa.sa_flags & 4"
            );
            if ((*old_sa).sa_flags & 4) != 0 {
                let _cmp = cmp_eq_impl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
                    rt::plain_callback(*(*old_sa).__sigaction_handler.sa_sigaction()),
                    rt::plain_callback(*(*current_sa).__sigaction_handler.sa_sigaction()),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"old_sa.__sigaction_handler.sa_sigaction == current_sa.__sigaction_handler.sa_sigaction"
                );
            } else {
                let _cmp = cmp_eq_impl_fn::<unsafe fn(i32)>(
                    rt::plain_callback((*old_sa).__sigaction_handler.sa_handler),
                    rt::plain_callback((*current_sa).__sigaction_handler.sa_handler),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"old_sa.__sigaction_handler.sa_handler == current_sa.__sigaction_handler.sa_handler"
                );
            }
        }
    }
}

pub static SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_stop_sampler_while_signal_pending_does_not_crash_test_test_info() {
    *SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StopSamplerWhileSignalPendingDoesNotCrash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            UniquePtrSamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest>>(TestFactoryImplVtable::<SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest>::new_sampler_test_stop_sampler_while_signal_pending_does_not_crash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleAndStopThread {
    pub base: Thread,
    pub sampler: *mut Sampler,
}

impl SampleAndStopThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, sampler: *mut Sampler) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"SampleAndStopThread".as_ptr(), 0));
        (*this).base.vptr = &raw const SAMPLE_AND_STOP_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sampler = sampler;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Sampler::do_sample((*this).sampler);
        Sampler::do_sample((*this).sampler);
        Sampler::stop((*this).sampler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleAndStopThreadVtable {
    pub destroy: unsafe fn(*mut SampleAndStopThread),
    pub delete: unsafe fn(*mut SampleAndStopThread),
    pub run: unsafe fn(*mut SampleAndStopThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SampleAndStopThread),
    pub dispatch: unsafe fn(*mut SampleAndStopThread),
}

impl rt::Destroy for SampleAndStopThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SampleAndStopThread) { SampleAndStopThread::destroy(this) }
}

pub static SAMPLE_AND_STOP_THREAD_VTABLE: rt::Const<(rt::VTable<SampleAndStopThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SampleAndStopThreadVtable {
            destroy: SampleAndStopThread::destroy,
            delete: |p0| unsafe {
                SampleAndStopThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: SampleAndStopThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

impl SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest),
    pub delete: unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest),
    pub set_up: unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest),
    pub tear_down: unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest),
    pub test_body: unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest),
    pub setup:
        unsafe fn(*mut SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTestVtable {
        destroy: SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest::destroy,
        delete: |p0| unsafe {
            SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn custom_sigprof_handler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestRestorePreviousSignalHandlerOnStopTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SamplerTestRestorePreviousSignalHandlerOnStopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(original_sa, sigaction);
        rt::local!(custom_sa, sigaction);
        *(*custom_sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(custom_sigprof_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*custom_sa).sa_mask);
        (*custom_sa).sa_flags = 4;
        check_eq!(
            0,
            rt::sigaction(27i32, custom_sa as *const rt::c_void, original_sa as *mut rt::c_void),
            c"0 == sigaction(27, &custom_sa, &original_sa)"
        );
        // Allocate the samplers on the heap rather than on the stack: when hardware
        // sandboxing is enabled, the main thread's stack is tagged with
        // extension_pkey, which is made read-only inside the SIGPROF signal
        // handler.
        rt::scoped!(
            UniquePtrCountingSampler,
            sampler1 = make_unique_isolate::<Isolate, CountingSampler>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        rt::scoped!(
            UniquePtrCountingSampler,
            sampler2 = make_unique_isolate::<Isolate, CountingSampler>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        Sampler::start(sampler1.arrow() as *mut Sampler);
        rt::local!(active_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &active_sa)"
        );
        let _cmp = cmp_ne_impl_fn(
            rt::plain_callback(*(*active_sa).__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler),
        );
        rt::check!(_cmp, v8_fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        Sampler::start(sampler2.arrow() as *mut Sampler);
        // Block SIGPROF while calling do_sample() on both samplers so the second call
        // deterministically coalesces with the first in-flight signal, then unblock
        // SIGPROF and verify that the single signal samples both samplers.
        rt::local!(sigprof_set, __sigset_t);
        rt::local!(old_sigset, __sigset_t);
        sigemptyset(sigprof_set);
        sigaddset(sigprof_set, 27);
        check_eq!(
            0,
            pthread_sigmask(0, sigprof_set, old_sigset),
            c"0 == pthread_sigmask(0, &sigprof_set, &old_sigset)"
        );
        Sampler::do_sample(sampler1.arrow() as *mut Sampler);
        Sampler::do_sample(sampler2.arrow() as *mut Sampler);
        check_eq!(0, CountingSampler::sample_count(sampler1.arrow()), c"0 == sampler1->sample_count()");
        check_eq!(0, CountingSampler::sample_count(sampler2.arrow()), c"0 == sampler2->sample_count()");
        check_eq!(
            0,
            pthread_sigmask(2, old_sigset, std::ptr::null_mut::<__sigset_t>()),
            c"0 == pthread_sigmask(2, &old_sigset, nullptr)"
        );
        check_eq!(1, CountingSampler::sample_count(sampler1.arrow()), c"1 == sampler1->sample_count()");
        check_eq!(1, CountingSampler::sample_count(sampler2.arrow()), c"1 == sampler2->sample_count()");
        Sampler::stop(sampler1.arrow() as *mut Sampler);
        check_eq!(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &active_sa)"
        );
        let _cmp = cmp_ne_impl_fn(
            rt::plain_callback(*(*active_sa).__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler),
        );
        rt::check!(_cmp, v8_fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        Sampler::stop(sampler2.arrow() as *mut Sampler);
        rt::local!(restored_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), restored_sa as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &restored_sa)"
        );
        check_eq!(4, (*restored_sa).sa_flags & 4, c"4 == restored_sa.sa_flags & 4");
        let _cmp = cmp_eq_impl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
            rt::plain_callback(*(*restored_sa).__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler),
        );
        rt::check!(_cmp, v8_fatal, c"restored_sa.__sigaction_handler.sa_sigaction == &CustomSigprofHandler");
        check_eq!(
            0,
            rt::sigaction(27i32, original_sa as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()),
            c"0 == sigaction(27, &original_sa, nullptr)"
        );
    }
}

pub static SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_restore_previous_signal_handler_on_stop_test_test_info() {
    *SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSamplerTestRestorePreviousSignalHandlerOnStopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RestorePreviousSignalHandlerOnStop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            UniquePtrSamplerTestRestorePreviousSignalHandlerOnStopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SamplerTestRestorePreviousSignalHandlerOnStopTest>>(TestFactoryImplVtable::<SamplerTestRestorePreviousSignalHandlerOnStopTest>::new_sampler_test_restore_previous_signal_handler_on_stop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTestRestorePreviousSignalHandlerOnStopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestRestorePreviousSignalHandlerOnStopTestVtable {
    pub destroy: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest),
    pub delete: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest),
    pub set_up: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest),
    pub tear_down: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest),
    pub test_body: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest),
    pub setup: unsafe fn(*mut SamplerTestRestorePreviousSignalHandlerOnStopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_VTABLE: rt::Const<(
    rt::VTable<SamplerTestRestorePreviousSignalHandlerOnStopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTestRestorePreviousSignalHandlerOnStopTestVtable {
        destroy: SamplerTestRestorePreviousSignalHandlerOnStopTest::destroy,
        delete: |p0| unsafe {
            SamplerTestRestorePreviousSignalHandlerOnStopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SamplerTestRestorePreviousSignalHandlerOnStopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
