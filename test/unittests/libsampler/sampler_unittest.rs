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
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Boolean, Integer, Name, String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_unwinder::{IsExternal, JS, RegisterState, SampleInfo};
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_32d5_d32d5, __Cr_unique_ptr_7713_97713, make_unique_T_712, unique_ptr_3151, unique_ptr_53a4,
    unique_ptr_85a5, unique_ptr_c4c1, unique_ptr_dfef,
};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CmpEQImpl_fn, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::libsampler::sampler::{AtomicGuard, Sampler, SamplerManager};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_CountingSampler_0, make_unique_TestSampler_0};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_fn_fn;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplingThread {
    pub base: Thread,
    pub sampler_: *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplingThread_vtable {
    pub destroy: unsafe fn(*mut TestSamplingThread),
    pub delete: unsafe fn(*mut TestSamplingThread),
    pub Run: unsafe fn(*mut TestSamplingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TestSamplingThread),
    pub Dispatch: unsafe fn(*mut TestSamplingThread),
}

impl rt::Destroy for TestSamplingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSamplingThread) { TestSamplingThread::dtor(this) }
}

pub static TestSamplingThread_VTABLE: rt::Const<(rt::VTable<TestSamplingThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestSamplingThread_vtable {
            destroy: TestSamplingThread::dtor,
            delete: |p0| unsafe {
                TestSamplingThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: TestSamplingThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl TestSamplingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    pub const kSamplerThreadStackSize: i32 = 64 * 1024;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sampler: *mut Sampler) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"TestSamplingThread".as_ptr(), Self::kSamplerThreadStackSize),
        );
        (*this).base.vptr = &raw const TestSamplingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sampler_ = sampler;
    }

    /// Implement Thread::Run().
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while Sampler::IsActive((*this).sampler_) {
            Sampler::DoSample((*this).sampler_);
            OS::Sleep(TimeDelta::FromMilliseconds(1));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampler {
    pub base: Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampler_vtable {
    pub destroy: unsafe fn(*mut TestSampler),
    pub delete: unsafe fn(*mut TestSampler),
    pub SampleStack: unsafe fn(*mut TestSampler, *const RegisterState),
}

pub static TestSampler_VTABLE: rt::Const<(rt::VTable<TestSampler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestSampler_vtable {
        destroy: TestSampler::dtor,
        delete: |p0| unsafe {
            TestSampler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: TestSampler::SampleStack,
    },
},));

impl TestSampler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Sampler::dtor(this as *mut Sampler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Sampler::ctor(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const TestSampler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn SampleStack(this: *mut Self, regs: *const RegisterState) {
        rt::local!(frames, [*mut rt::c_void; Sampler::kMaxFramesCount as usize]);
        let mut sample_info = rt::room!(SampleInfo);
        Isolate::GetStackSample(
            Sampler::isolate(this as *const Sampler),
            regs,
            frames as *mut *mut rt::c_void,
            Sampler::kMaxFramesCount as usize,
            &raw mut sample_info,
        );
        if (*this).base.is_counting_samples_ {
            if sample_info.vm_state == JS {
                (*this).base.js_sample_count_ = (*this).base.js_sample_count_.wrapping_add(1);
            }
            if IsExternal(sample_info.vm_state) {
                (*this).base.external_sample_count_ = (*this).base.external_sample_count_.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestApiCallbacks {
    pub _empty: u8,
}

impl TestApiCallbacks {
    #[inline]
    pub unsafe fn Getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {}

    pub unsafe fn Getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::Getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn Setter(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {}

    pub unsafe fn Setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

pub unsafe fn RunSampler(
    env: Local<Context>,
    function: Local<Function>,
    argv: *mut Local<Value>,
    argc: i32,
    min_js_samples: u32,
    min_external_samples: u32,
) {
    // Allocate the sampler on the heap rather than on the stack: when hardware
    // sandboxing is enabled, the main thread's stack is tagged with
    // extension_pkey_, which is made read-only inside the SIGPROF signal
    // handler.
    let mut sampler = make_unique_TestSampler_0(Isolate::GetCurrent());
    let _sampler = rt::guard(&raw mut sampler);
    rt::local!(thread, TestSamplingThread);
    TestSamplingThread::ctor(thread, sampler.get() as *mut Sampler);
    let _thread = rt::guard(thread);
    Sampler::Start(sampler.op_arrow() as *mut Sampler);
    Sampler::StartCountingSamples(sampler.op_arrow() as *mut Sampler);
    Thread::StartSynchronously(thread as *mut Thread);
    loop {
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            env,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env))),
            argc,
            argv,
        ));
        if !(Sampler::js_sample_count(sampler.op_arrow() as *const Sampler) < min_js_samples
            || Sampler::external_sample_count(sampler.op_arrow() as *const Sampler) < min_external_samples)
        {
            break;
        }
    }
    Sampler::Stop(sampler.op_arrow() as *mut Sampler);
    Thread::Join(thread as *mut Thread);
}

pub static sampler_test_source: rt::Global<*const i8> = rt::Global::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr());

pub unsafe fn GetFunction(env: Local<Context>, name: *const i8) -> Local<Function> {
    MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            Isolate::GetCurrent(),
            name,
            new_string_type::kNormal,
            -1,
        ))),
    ))
    .v8_As_const_432_fa655::<Function>()
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kTestApiCallbacksTag: u16 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_LibSamplerCollectSample_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_LibSamplerCollectSample_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test),
    pub delete: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test),
    pub Setup: unsafe fn(*mut SamplerTest_LibSamplerCollectSample_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_LibSamplerCollectSample_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_LibSamplerCollectSample_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_LibSamplerCollectSample_Test_vtable {
        destroy: SamplerTest_LibSamplerCollectSample_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_LibSamplerCollectSample_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_LibSamplerCollectSample_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_LibSamplerCollectSample_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_LibSamplerCollectSample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let func_template = FunctionTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let instance_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const func_template));
        let mut accessors = rt::room!(TestApiCallbacks);
        let data = External::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut accessors as *mut rt::c_void,
            kTestApiCallbacksTag,
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const instance_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"foo".as_ptr(),
            )),
            Some(TestApiCallbacks::Getter_plain),
            Some(TestApiCallbacks::Setter_plain),
            Local::<Data>::new_T_373::<External>(data),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const func_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
            Local::<Function>::op_arrow(&raw const func),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )))),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"instance".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<Object>(instance),
        ));
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            *sampler_test_source.p(),
        );
        let function = GetFunction(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            c"start".as_ptr(),
        );
        let repeat_count: i32 = 100;
        let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Integer>(Integer::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            repeat_count,
        ))];
        RunSampler(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            function,
            &raw mut args as *mut Local<Value>,
            rt::len(&raw const args) as i32,
            100,
            100,
        );
    }
}

pub static SamplerTest_LibSamplerCollectSample_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_LibSamplerCollectSample_Test_test_info_() {
    *SamplerTest_LibSamplerCollectSample_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_85a5);
            string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LibSamplerCollectSample".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                    120,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                    120,
                ),
                unique_ptr_85a5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_LibSamplerCollectSample_Test>>(
                        TestFactoryImpl::<SamplerTest_LibSamplerCollectSample_Test>::internal_new_dec21(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SamplerTest_LibSamplerCollectSample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingSampler {
    pub base: Sampler,
    pub sample_count_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingSampler_vtable {
    pub destroy: unsafe fn(*mut CountingSampler),
    pub delete: unsafe fn(*mut CountingSampler),
    pub SampleStack: unsafe fn(*mut CountingSampler, *const RegisterState),
}

impl rt::Destroy for CountingSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CountingSampler) { CountingSampler::dtor(this) }
}

pub static CountingSampler_VTABLE: rt::Const<(rt::VTable<CountingSampler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CountingSampler_vtable {
        destroy: CountingSampler::dtor,
        delete: |p0| unsafe {
            CountingSampler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: CountingSampler::SampleStack,
    },
},));

impl CountingSampler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Sampler::dtor(this as *mut Sampler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Sampler::ctor(this as *mut Sampler, isolate);
        (*this).base.vptr = &raw const CountingSampler_VTABLE.0.0.slots as *const rt::Table;
        (*this).sample_count_ = 0;
    }

    #[inline]
    pub unsafe fn SampleStack(this: *mut Self, regs: *const RegisterState) {
        (*this).sample_count_ = (*this).sample_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn sample_count(this: *mut Self) -> i32 { (*this).sample_count_ }

    #[inline]
    pub unsafe fn set_active(this: *mut Self, active: bool) { Sampler::SetActive(this as *mut Sampler, active); }

    #[inline]
    pub unsafe fn set_should_record_sample(this: *mut Self) { Sampler::SetShouldRecordSample(this as *mut Sampler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_SamplerManager_AddRemoveSampler_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_SamplerManager_AddRemoveSampler_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test),
    pub delete: unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test),
    pub Setup:
        unsafe fn(*mut SamplerTest_SamplerManager_AddRemoveSampler_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_SamplerManager_AddRemoveSampler_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_SamplerManager_AddRemoveSampler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_SamplerManager_AddRemoveSampler_Test_vtable {
        destroy: SamplerTest_SamplerManager_AddRemoveSampler_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_SamplerManager_AddRemoveSampler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_SamplerManager_AddRemoveSampler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_SamplerManager_AddRemoveSampler_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_SamplerManager_AddRemoveSampler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let manager = SamplerManager::instance();
        rt::local!(sampler1, CountingSampler);
        CountingSampler::ctor(
            sampler1,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _sampler1 = rt::guard(sampler1);
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, CountingSampler::sample_count(sampler1));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler1.sample_count()");
        SamplerManager::AddSampler(manager, sampler1 as *mut Sampler);
        rt::local!(state, RegisterState);
        RegisterState::ctor(state);
        let _state = rt::guard(state);
        SamplerManager::DoSample(manager, state);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, CountingSampler::sample_count(sampler1));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1.sample_count()");
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        SamplerManager::RemoveSampler(manager, sampler1 as *mut Sampler);
        CountingSampler::set_active(sampler1, false);
        SamplerManager::DoSample(manager, state);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, CountingSampler::sample_count(sampler1));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1.sample_count()");
    }
}

pub static SamplerTest_SamplerManager_AddRemoveSampler_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_SamplerManager_AddRemoveSampler_Test_test_info_() {
    *SamplerTest_SamplerManager_AddRemoveSampler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3151);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SamplerManager_AddRemoveSampler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_3151::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_SamplerManager_AddRemoveSampler_Test>>(
                    TestFactoryImpl::<SamplerTest_SamplerManager_AddRemoveSampler_Test>::internal_new_b62db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_SamplerManager_AddRemoveSampler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_SamplerManager_DoesNotReAdd_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_SamplerManager_DoesNotReAdd_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test),
    pub delete: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test),
    pub Setup: unsafe fn(*mut SamplerTest_SamplerManager_DoesNotReAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_SamplerManager_DoesNotReAdd_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_SamplerManager_DoesNotReAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_SamplerManager_DoesNotReAdd_Test_vtable {
        destroy: SamplerTest_SamplerManager_DoesNotReAdd_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_SamplerManager_DoesNotReAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_SamplerManager_DoesNotReAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_SamplerManager_DoesNotReAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_SamplerManager_DoesNotReAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Add the same sampler twice, but check we only get one sample for it.
        let manager = SamplerManager::instance();
        rt::local!(sampler1, CountingSampler);
        CountingSampler::ctor(
            sampler1,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _sampler1 = rt::guard(sampler1);
        CountingSampler::set_active(sampler1, true);
        CountingSampler::set_should_record_sample(sampler1);
        SamplerManager::AddSampler(manager, sampler1 as *mut Sampler);
        SamplerManager::AddSampler(manager, sampler1 as *mut Sampler);
        rt::local!(state, RegisterState);
        RegisterState::ctor(state);
        let _state = rt::guard(state);
        SamplerManager::DoSample(manager, state);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, CountingSampler::sample_count(sampler1));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1.sample_count()");
        SamplerManager::RemoveSampler(manager, sampler1 as *mut Sampler);
        CountingSampler::set_active(sampler1, false);
    }
}

pub static SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_() {
    *SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53a4);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SamplerManager_DoesNotReAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            unique_ptr_53a4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_SamplerManager_DoesNotReAdd_Test>>(
                    TestFactoryImpl::<SamplerTest_SamplerManager_DoesNotReAdd_Test>::internal_new_96992(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_SamplerManager_DoesNotReAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test),
    pub delete: unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test),
    pub Setup:
        unsafe fn(*mut SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_vtable {
        destroy: SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut atomic = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        {
            rt::local!(guard, AtomicGuard);
            AtomicGuard::ctor(guard, &raw mut atomic, false);
            let _guard = rt::guard(guard);
            rt::check!(AtomicGuard::is_success(guard), V8_Fatal, c"guard.is_success()");
            rt::local!(guard2, AtomicGuard);
            AtomicGuard::ctor(guard2, &raw mut atomic, false);
            let _guard2 = rt::guard(guard2);
            rt::check!(!AtomicGuard::is_success(guard2), V8_Fatal, c"!guard2.is_success()");
        }
        rt::local!(guard, AtomicGuard);
        AtomicGuard::ctor(guard, &raw mut atomic, false);
        let _guard_2 = rt::guard(guard);
        rt::check!(AtomicGuard::is_success(guard), V8_Fatal, c"guard.is_success()");
    }
}

pub static SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_() {
    *SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4c1);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicGuard_GetNonBlockingSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_c4c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test>>(
                    TestFactoryImpl::<SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test>::internal_new_23489(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetBlockingSuccess_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetBlockingSuccess_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test),
    pub delete: unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test),
    pub Setup:
        unsafe fn(*mut SamplerTest_AtomicGuard_GetBlockingSuccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_AtomicGuard_GetBlockingSuccess_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_AtomicGuard_GetBlockingSuccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_AtomicGuard_GetBlockingSuccess_Test_vtable {
        destroy: SamplerTest_AtomicGuard_GetBlockingSuccess_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_AtomicGuard_GetBlockingSuccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_AtomicGuard_GetBlockingSuccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_AtomicGuard_GetBlockingSuccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_AtomicGuard_GetBlockingSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut atomic = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        {
            rt::local!(guard, AtomicGuard);
            AtomicGuard::ctor(guard, &raw mut atomic, true);
            let _guard = rt::guard(guard);
            rt::check!(AtomicGuard::is_success(guard), V8_Fatal, c"guard.is_success()");
            rt::local!(guard2, AtomicGuard);
            AtomicGuard::ctor(guard2, &raw mut atomic, false);
            let _guard2 = rt::guard(guard2);
            rt::check!(!AtomicGuard::is_success(guard2), V8_Fatal, c"!guard2.is_success()");
        }
        rt::local!(guard, AtomicGuard);
        AtomicGuard::ctor(guard, &raw mut atomic, true);
        let _guard_2 = rt::guard(guard);
        rt::check!(AtomicGuard::is_success(guard), V8_Fatal, c"guard.is_success()");
    }
}

pub static SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_() {
    *SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7713_97713);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicGuard_GetBlockingSuccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            __Cr_unique_ptr_7713_97713::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_AtomicGuard_GetBlockingSuccess_Test>>(
                    TestFactoryImpl::<SamplerTest_AtomicGuard_GetBlockingSuccess_Test>::internal_new_e877b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_AtomicGuard_GetBlockingSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test),
    pub delete: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test),
    pub Setup: unsafe fn(
        *mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_vtable {
        destroy: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(old_sa, sigaction);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), old_sa as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &old_sa)");
        for _ in 0..100i32 {
            // Allocate the sampler on the heap rather than on the stack: when hardware
            // sandboxing is enabled, the main thread's stack is tagged with
            // extension_pkey_, which is made read-only inside the SIGPROF signal
            // handler.
            let mut sampler =
                make_unique_CountingSampler_0(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ));
            let _sampler = rt::guard(&raw mut sampler);
            Sampler::Start(sampler.op_arrow() as *mut Sampler);
            rt::local!(thread, SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread);
            SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::ctor(
                thread,
                sampler.get() as *mut Sampler,
            );
            let _thread = rt::guard(thread);
            rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
            Thread::Join(thread as *mut Thread);
            rt::local!(current_sa, sigaction);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), current_sa as *mut rt::c_void),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &current_sa)");
            let _cmp = base_CmpEQImpl_T_T_424_52daf((*old_sa).sa_flags & 4, (*current_sa).sa_flags & 4);
            rt::check!(_cmp, V8_Fatal, c"old_sa.sa_flags & 4 == current_sa.sa_flags & 4");
            if ((*old_sa).sa_flags & 4) != 0 {
                let _cmp = CmpEQImpl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
                    rt::plain_callback(*(*old_sa).__sigaction_handler.sa_sigaction()),
                    rt::plain_callback(*(*current_sa).__sigaction_handler.sa_sigaction()),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"old_sa.__sigaction_handler.sa_sigaction == current_sa.__sigaction_handler.sa_sigaction"
                );
            } else {
                let _cmp = CmpEQImpl_fn::<unsafe fn(i32)>(
                    rt::plain_callback((*old_sa).__sigaction_handler.sa_handler),
                    rt::plain_callback((*current_sa).__sigaction_handler.sa_handler),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"old_sa.__sigaction_handler.sa_handler == current_sa.__sigaction_handler.sa_handler"
                );
            }
        }
    }
}

pub static SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_test_info_() {
    *SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_32d5_d32d5);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StopSamplerWhileSignalPendingDoesNotCrash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            __Cr_unique_ptr_32d5_d32d5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test>,
                >(TestFactoryImpl::<
                    SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test,
                >::internal_new_b4f84());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread {
    pub base: Thread,
    pub sampler_: *mut Sampler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread_vtable {
    pub destroy:
        unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread),
    pub delete: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread),
    pub Run: unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread),
    pub NotifyStartedAndDispatch:
        unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread),
    pub Dispatch:
        unsafe fn(*mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread),
}

impl rt::Destroy for SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread,
    ) {
        SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::dtor(this)
    }
}

pub static SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread_VTABLE: rt::Const<
    (rt::VTable<SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread_vtable {
        destroy: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::dtor,
        delete: |p0| unsafe {
            SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, sampler: *mut Sampler) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"SampleAndStopThread".as_ptr(), 0));
        (*this).base.vptr =
            &raw const SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        (*this).sampler_ = sampler;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Sampler::DoSample((*this).sampler_);
        Sampler::DoSample((*this).sampler_);
        Sampler::Stop((*this).sampler_);
    }
}

pub unsafe fn CustomSigprofHandler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_RestorePreviousSignalHandlerOnStop_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_RestorePreviousSignalHandlerOnStop_Test_vtable {
    pub destroy: unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test),
    pub delete: unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test),
    pub SetUp: unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test),
    pub TearDown: unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test),
    pub TestBody: unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test),
    pub Setup:
        unsafe fn(*mut SamplerTest_RestorePreviousSignalHandlerOnStop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SamplerTest_RestorePreviousSignalHandlerOnStop_Test_VTABLE: rt::Const<(
    rt::VTable<SamplerTest_RestorePreviousSignalHandlerOnStop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SamplerTest_RestorePreviousSignalHandlerOnStop_Test_vtable {
        destroy: SamplerTest_RestorePreviousSignalHandlerOnStop_Test::dtor,
        delete: |p0| unsafe {
            SamplerTest_RestorePreviousSignalHandlerOnStop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SamplerTest_RestorePreviousSignalHandlerOnStop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SamplerTest_RestorePreviousSignalHandlerOnStop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_RestorePreviousSignalHandlerOnStop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(original_sa, sigaction);
        rt::local!(custom_sa, sigaction);
        *(*custom_sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(CustomSigprofHandler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*custom_sa).sa_mask);
        (*custom_sa).sa_flags = 4;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, custom_sa as *const rt::c_void, original_sa as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, &custom_sa, &original_sa)");
        // Allocate the samplers on the heap rather than on the stack: when hardware
        // sandboxing is enabled, the main thread's stack is tagged with
        // extension_pkey_, which is made read-only inside the SIGPROF signal
        // handler.
        let mut sampler1 =
            make_unique_CountingSampler_0(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _sampler1 = rt::guard(&raw mut sampler1);
        let mut sampler2 =
            make_unique_CountingSampler_0(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _sampler2 = rt::guard(&raw mut sampler2);
        Sampler::Start(sampler1.op_arrow() as *mut Sampler);
        rt::local!(active_sa, sigaction);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &active_sa)");
        let _cmp = CmpNEImpl_fn_fn(
            rt::plain_callback(*(*active_sa).__sigaction_handler.sa_sigaction()),
            Some(CustomSigprofHandler),
        );
        rt::check!(_cmp, V8_Fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        Sampler::Start(sampler2.op_arrow() as *mut Sampler);
        // Block SIGPROF while calling DoSample() on both samplers so the second call
        // deterministically coalesces with the first in-flight signal, then unblock
        // SIGPROF and verify that the single signal samples both samplers.
        rt::local!(sigprof_set, __sigset_t);
        rt::local!(old_sigset, __sigset_t);
        sigemptyset(sigprof_set);
        sigaddset(sigprof_set, 27);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, pthread_sigmask(0, sigprof_set, old_sigset));
        rt::check!(_cmp, V8_Fatal, c"0 == pthread_sigmask(0, &sigprof_set, &old_sigset)");
        Sampler::DoSample(sampler1.op_arrow() as *mut Sampler);
        Sampler::DoSample(sampler2.op_arrow() as *mut Sampler);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, CountingSampler::sample_count(sampler1.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler1->sample_count()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, CountingSampler::sample_count(sampler2.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler2->sample_count()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, pthread_sigmask(2, old_sigset, std::ptr::null_mut::<__sigset_t>()));
        rt::check!(_cmp, V8_Fatal, c"0 == pthread_sigmask(2, &old_sigset, nullptr)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, CountingSampler::sample_count(sampler1.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1->sample_count()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, CountingSampler::sample_count(sampler2.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler2->sample_count()");
        Sampler::Stop(sampler1.op_arrow() as *mut Sampler);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &active_sa)");
        let _cmp = CmpNEImpl_fn_fn(
            rt::plain_callback(*(*active_sa).__sigaction_handler.sa_sigaction()),
            Some(CustomSigprofHandler),
        );
        rt::check!(_cmp, V8_Fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        Sampler::Stop(sampler2.op_arrow() as *mut Sampler);
        rt::local!(restored_sa, sigaction);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), restored_sa as *mut rt::c_void),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &restored_sa)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, (*restored_sa).sa_flags & 4);
        rt::check!(_cmp, V8_Fatal, c"4 == restored_sa.sa_flags & 4");
        let _cmp = CmpEQImpl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
            rt::plain_callback(*(*restored_sa).__sigaction_handler.sa_sigaction()),
            Some(CustomSigprofHandler),
        );
        rt::check!(_cmp, V8_Fatal, c"restored_sa.__sigaction_handler.sa_sigaction == &CustomSigprofHandler");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::sigaction(27i32, original_sa as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, &original_sa, nullptr)");
    }
}

pub static SamplerTest_RestorePreviousSignalHandlerOnStop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_RestorePreviousSignalHandlerOnStop_Test_test_info_() {
    *SamplerTest_RestorePreviousSignalHandlerOnStop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfef);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RestorePreviousSignalHandlerOnStop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            unique_ptr_dfef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SamplerTest_RestorePreviousSignalHandlerOnStop_Test>>(
                    TestFactoryImpl::<SamplerTest_RestorePreviousSignalHandlerOnStop_Test>::internal_new_1b6cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_RestorePreviousSignalHandlerOnStop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
