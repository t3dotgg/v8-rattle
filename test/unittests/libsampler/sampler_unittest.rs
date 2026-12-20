// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
// Tests of sampler functionalities.
//
// From test/unittests/libsampler/sampler-unittest.cc

use crate::imports::{pthread_sigmask, sigaddset, sigemptyset};
use crate::include::v8_context::Context;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_Function, Local_FunctionTemplate, Local_Name, Local_Object,
    Local_ObjectTemplate, Local_Signature, Local_Value, MaybeLocal_Function, MaybeLocal_Object, MaybeLocal_String_,
    MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Integer, String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, Template, constructor_behavior};
use crate::include::v8_unwinder::{IsExternal, JS, RegisterState, SampleInfo};
use crate::lib::__atomic::atomic::atomic_bool;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::libsampler::sampler::{AtomicGuard, Sampler, SamplerManager};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_181d_712_c181d, __Cr_make_unique_2c50_712_a2c50, __Cr_unique_ptr_32d5_d32d5,
    __Cr_unique_ptr_7713_97713, make_unique_677c, make_unique_755e, make_unique_CountingSampler_Isolate_ptr_0,
    make_unique_TestSampler_Isolate_ptr_0, make_unique_a36c, make_unique_b89f, make_unique_d702, unique_ptr_3151,
    unique_ptr_53a4, unique_ptr_85a5, unique_ptr_c4c1, unique_ptr_dfef,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpNEImpl_fn_fn, base_CmpEQImpl_fn_fn_fn_fn_424_b8245, base_CmpEQImpl_fn_fn_fn_fn_424_f9be4,
};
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

    // Implement Thread::Run().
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
        rt::large!(frames, [*mut rt::c_void; 255]);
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
    pub unsafe fn Getter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {}

    pub unsafe fn Getter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::Getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn Setter(name: Local_Name, value: Local_Value, info: *const PropertyCallbackInfo_Boolean) {}

    pub unsafe fn Setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

pub unsafe fn RunSampler(
    env: Local_Context,
    function: Local_Function,
    argv: *mut Local_Value,
    argc: i32,
    min_js_samples: u32,
    min_external_samples: u32,
) {
    // Allocate the sampler on the heap rather than on the stack: when hardware
    // sandboxing is enabled, the main thread's stack is tagged with
    // extension_pkey_, which is made read-only inside the SIGPROF signal
    // handler.
    let mut sampler = make_unique_TestSampler_Isolate_ptr_0(Isolate::GetCurrent());
    let _sampler = rt::guard(&raw mut sampler);
    rt::large!(thread, TestSamplingThread);
    TestSamplingThread::ctor(thread, sampler.get() as *mut Sampler);
    let _thread = rt::guard(thread);
    Sampler::Start(sampler.op_arrow() as *mut Sampler);
    Sampler::StartCountingSamples(sampler.op_arrow() as *mut Sampler);
    Thread::StartSynchronously(thread as *mut Thread);
    loop {
        MaybeLocal_Value::ToLocalChecked(&mut Function::Call(
            Local_Function::op_arrow(&raw const function),
            env,
            Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const env))),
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

pub unsafe fn GetFunction(env: Local_Context, name: *const i8) -> Local_Function {
    MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const env))),
        env,
        Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            Isolate::GetCurrent(),
            name,
            new_string_type::kNormal,
            -1,
        ))),
    ))
    .As_Function()
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kTestApiCallbacksTag: u16 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_LibSamplerCollectSample_Test {
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_LibSamplerCollectSample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let func_template = FunctionTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let instance_template =
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const func_template));
        let mut accessors = rt::room!(TestApiCallbacks);
        let data = External::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            &raw mut accessors as *mut rt::c_void,
            kTestApiCallbacksTag,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const instance_template) as *mut Template,
            Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"foo".as_ptr())),
            Some(TestApiCallbacks::Getter_plain),
            Some(TestApiCallbacks::Setter_plain),
            Local_Data::new_External(data),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        let func = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&raw const func_template),
            TestWithContext::context(this as *const TestWithContext),
        ));
        let instance = MaybeLocal_Object::ToLocalChecked(&mut Function::NewInstance(
            Local_Function::op_arrow(&raw const func),
            TestWithContext::context(this as *const TestWithContext),
        ));
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"instance".as_ptr(),
            )),
            Local_Value::new_Object(instance),
        ));
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, *sampler_test_source.p());
        let function = GetFunction(TestWithContext::context(this as *const TestWithContext), c"start".as_ptr());
        let repeat_count: i32 = 100;
        let mut args: [Local_Value; 1] = [Local_Value::new_Integer(Integer::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            repeat_count,
        ))];
        RunSampler(
            TestWithContext::context(this as *const TestWithContext),
            function,
            &raw mut args as *mut Local_Value,
            size_of::<[i8; 1]>() as i32,
            100,
            100,
        );
    }
}

pub static SamplerTest_LibSamplerCollectSample_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_LibSamplerCollectSample_Test_test_info_() {
    *SamplerTest_LibSamplerCollectSample_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85a5);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_85a5::release({
                *t_4.p() = __Cr_make_unique_181d_712_c181d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_LibSamplerCollectSample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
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
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_SamplerManager_AddRemoveSampler_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let manager = SamplerManager::instance();
        let mut sampler1 = rt::room!(CountingSampler);
        CountingSampler::ctor(&raw mut sampler1, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _sampler1 = rt::guard(&raw mut sampler1);
        CountingSampler::set_active(&raw mut sampler1, true);
        CountingSampler::set_should_record_sample(&raw mut sampler1);
        let _cmp = CmpEQImpl_i32_i32(0, CountingSampler::sample_count(&raw mut sampler1));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler1.sample_count()");
        SamplerManager::AddSampler(manager, &raw mut sampler1 as *mut Sampler);
        let mut state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut state);
        let _state = rt::guard(&raw mut state);
        SamplerManager::DoSample(manager, &raw const state);
        let _cmp = CmpEQImpl_i32_i32(1, CountingSampler::sample_count(&raw mut sampler1));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1.sample_count()");
        CountingSampler::set_active(&raw mut sampler1, true);
        CountingSampler::set_should_record_sample(&raw mut sampler1);
        SamplerManager::RemoveSampler(manager, &raw mut sampler1 as *mut Sampler);
        CountingSampler::set_active(&raw mut sampler1, false);
        SamplerManager::DoSample(manager, &raw const state);
        let _cmp = CmpEQImpl_i32_i32(1, CountingSampler::sample_count(&raw mut sampler1));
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
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_3151::release({
                *t_4.p() = __Cr_make_unique_2c50_712_a2c50();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_SamplerManager_AddRemoveSampler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_SamplerManager_DoesNotReAdd_Test {
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_SamplerManager_DoesNotReAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Add the same sampler twice, but check we only get one sample for it.
        let manager = SamplerManager::instance();
        let mut sampler1 = rt::room!(CountingSampler);
        CountingSampler::ctor(&raw mut sampler1, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _sampler1 = rt::guard(&raw mut sampler1);
        CountingSampler::set_active(&raw mut sampler1, true);
        CountingSampler::set_should_record_sample(&raw mut sampler1);
        SamplerManager::AddSampler(manager, &raw mut sampler1 as *mut Sampler);
        SamplerManager::AddSampler(manager, &raw mut sampler1 as *mut Sampler);
        let mut state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut state);
        let _state = rt::guard(&raw mut state);
        SamplerManager::DoSample(manager, &raw const state);
        let _cmp = CmpEQImpl_i32_i32(1, CountingSampler::sample_count(&raw mut sampler1));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1.sample_count()");
        SamplerManager::RemoveSampler(manager, &raw mut sampler1 as *mut Sampler);
        CountingSampler::set_active(&raw mut sampler1, false);
    }
}

pub static SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_() {
    *SamplerTest_SamplerManager_DoesNotReAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_53a4);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                189,
            ),
            unique_ptr_53a4::release({
                *t_4.p() = make_unique_677c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_SamplerManager_DoesNotReAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test {
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut atomic = atomic_bool::new_bool(false);
        {
            let mut guard = rt::room!(AtomicGuard);
            AtomicGuard::ctor(&raw mut guard, &raw mut atomic, false);
            let _guard = rt::guard(&raw mut guard);
            rt::check!(AtomicGuard::is_success(&raw const guard), V8_Fatal, c"guard.is_success()");
            let mut guard2 = rt::room!(AtomicGuard);
            AtomicGuard::ctor(&raw mut guard2, &raw mut atomic, false);
            let _guard2 = rt::guard(&raw mut guard2);
            rt::check!(!AtomicGuard::is_success(&raw const guard2), V8_Fatal, c"!guard2.is_success()");
        }
        let mut guard = rt::room!(AtomicGuard);
        AtomicGuard::ctor(&raw mut guard, &raw mut atomic, false);
        let _guard_2 = rt::guard(&raw mut guard);
        rt::check!(AtomicGuard::is_success(&raw const guard), V8_Fatal, c"guard.is_success()");
    }
}

pub static SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_() {
    *SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4c1);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_c4c1::release({
                *t_4.p() = make_unique_755e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_AtomicGuard_GetNonBlockingSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_AtomicGuard_GetBlockingSuccess_Test {
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_AtomicGuard_GetBlockingSuccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut atomic = atomic_bool::new_bool(false);
        {
            let mut guard = rt::room!(AtomicGuard);
            AtomicGuard::ctor(&raw mut guard, &raw mut atomic, true);
            let _guard = rt::guard(&raw mut guard);
            rt::check!(AtomicGuard::is_success(&raw const guard), V8_Fatal, c"guard.is_success()");
            let mut guard2 = rt::room!(AtomicGuard);
            AtomicGuard::ctor(&raw mut guard2, &raw mut atomic, false);
            let _guard2 = rt::guard(&raw mut guard2);
            rt::check!(!AtomicGuard::is_success(&raw const guard2), V8_Fatal, c"!guard2.is_success()");
        }
        let mut guard = rt::room!(AtomicGuard);
        AtomicGuard::ctor(&raw mut guard, &raw mut atomic, true);
        let _guard_2 = rt::guard(&raw mut guard);
        rt::check!(AtomicGuard::is_success(&raw const guard), V8_Fatal, c"guard.is_success()");
    }
}

pub static SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_() {
    *SamplerTest_AtomicGuard_GetBlockingSuccess_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7713_97713);
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                218,
            ),
            __Cr_unique_ptr_7713_97713::release({
                *t_4.p() = make_unique_b89f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_AtomicGuard_GetBlockingSuccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test {
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(old_sa, sigaction);
        let _cmp =
            CmpEQImpl_i32_i32(0, rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), old_sa as *mut rt::c_void));
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &old_sa)");
        for _ in 0..100i32 {
            // Allocate the sampler on the heap rather than on the stack: when hardware
            // sandboxing is enabled, the main thread's stack is tagged with
            // extension_pkey_, which is made read-only inside the SIGPROF signal
            // handler.
            let mut sampler = make_unique_CountingSampler_Isolate_ptr_0(v8_TestWithIsolate::isolate(
                this as *const v8_TestWithIsolate,
            ));
            let _sampler = rt::guard(&raw mut sampler);
            Sampler::Start(sampler.op_arrow() as *mut Sampler);
            rt::large!(thread, SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread);
            SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test_TestBody_SampleAndStopThread::ctor(
                thread,
                sampler.get() as *mut Sampler,
            );
            let _thread = rt::guard(thread);
            rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
            Thread::Join(thread as *mut Thread);
            rt::large!(current_sa, sigaction);
            let _cmp = CmpEQImpl_i32_i32(
                0,
                rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), current_sa as *mut rt::c_void),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &current_sa)");
            let _cmp = CmpEQImpl_i32_i32((*old_sa).sa_flags & 4, (*current_sa).sa_flags & 4);
            rt::check!(_cmp, V8_Fatal, c"old_sa.sa_flags & 4 == current_sa.sa_flags & 4");
            if ((*old_sa).sa_flags & 4) != 0 {
                let _cmp = base_CmpEQImpl_fn_fn_fn_fn_424_f9be4(
                    rt::plain_callback(*(*old_sa).__sigaction_handler.sa_sigaction()),
                    rt::plain_callback(*(*current_sa).__sigaction_handler.sa_sigaction()),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"old_sa.__sigaction_handler.sa_sigaction == current_sa.__sigaction_handler.sa_sigaction"
                );
            } else {
                let _cmp = base_CmpEQImpl_fn_fn_fn_fn_424_b8245(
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
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                231,
            ),
            __Cr_unique_ptr_32d5_d32d5::release({
                *t_4.p() = make_unique_a36c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_StopSamplerWhileSignalPendingDoesNotCrash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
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
    pub base: TestWithContext,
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
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SamplerTest_RestorePreviousSignalHandlerOnStop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(original_sa, sigaction);
        rt::large!(custom_sa, sigaction);
        *(*custom_sa).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(CustomSigprofHandler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*custom_sa).sa_mask);
        (*custom_sa).sa_flags = 4;
        let _cmp =
            CmpEQImpl_i32_i32(0, rt::sigaction(27i32, custom_sa as *const rt::c_void, original_sa as *mut rt::c_void));
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, &custom_sa, &original_sa)");
        // Allocate the samplers on the heap rather than on the stack: when hardware
        // sandboxing is enabled, the main thread's stack is tagged with
        // extension_pkey_, which is made read-only inside the SIGPROF signal
        // handler.
        let mut sampler1 =
            make_unique_CountingSampler_Isolate_ptr_0(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _sampler1 = rt::guard(&raw mut sampler1);
        let mut sampler2 =
            make_unique_CountingSampler_Isolate_ptr_0(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let _sampler2 = rt::guard(&raw mut sampler2);
        Sampler::Start(sampler1.op_arrow() as *mut Sampler);
        rt::large!(active_sa, sigaction);
        let _cmp =
            CmpEQImpl_i32_i32(0, rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void));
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
        rt::large!(sigprof_set, __sigset_t);
        rt::large!(old_sigset, __sigset_t);
        sigemptyset(sigprof_set);
        sigaddset(sigprof_set, 27);
        let _cmp = CmpEQImpl_i32_i32(0, pthread_sigmask(0, sigprof_set, old_sigset));
        rt::check!(_cmp, V8_Fatal, c"0 == pthread_sigmask(0, &sigprof_set, &old_sigset)");
        Sampler::DoSample(sampler1.op_arrow() as *mut Sampler);
        Sampler::DoSample(sampler2.op_arrow() as *mut Sampler);
        let _cmp = CmpEQImpl_i32_i32(0, CountingSampler::sample_count(sampler1.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler1->sample_count()");
        let _cmp = CmpEQImpl_i32_i32(0, CountingSampler::sample_count(sampler2.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"0 == sampler2->sample_count()");
        let _cmp = CmpEQImpl_i32_i32(0, pthread_sigmask(2, old_sigset, std::ptr::null_mut::<__sigset_t>()));
        rt::check!(_cmp, V8_Fatal, c"0 == pthread_sigmask(2, &old_sigset, nullptr)");
        let _cmp = CmpEQImpl_i32_i32(1, CountingSampler::sample_count(sampler1.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler1->sample_count()");
        let _cmp = CmpEQImpl_i32_i32(1, CountingSampler::sample_count(sampler2.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == sampler2->sample_count()");
        Sampler::Stop(sampler1.op_arrow() as *mut Sampler);
        let _cmp =
            CmpEQImpl_i32_i32(0, rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), active_sa as *mut rt::c_void));
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &active_sa)");
        let _cmp = CmpNEImpl_fn_fn(
            rt::plain_callback(*(*active_sa).__sigaction_handler.sa_sigaction()),
            Some(CustomSigprofHandler),
        );
        rt::check!(_cmp, V8_Fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        Sampler::Stop(sampler2.op_arrow() as *mut Sampler);
        rt::large!(restored_sa, sigaction);
        let _cmp =
            CmpEQImpl_i32_i32(0, rt::sigaction(27i32, std::ptr::null::<rt::c_void>(), restored_sa as *mut rt::c_void));
        rt::check!(_cmp, V8_Fatal, c"0 == sigaction(27, nullptr, &restored_sa)");
        let _cmp = CmpEQImpl_i32_i32(4, (*restored_sa).sa_flags & 4);
        rt::check!(_cmp, V8_Fatal, c"4 == restored_sa.sa_flags & 4");
        let _cmp = base_CmpEQImpl_fn_fn_fn_fn_424_f9be4(
            rt::plain_callback(*(*restored_sa).__sigaction_handler.sa_sigaction()),
            Some(CustomSigprofHandler),
        );
        rt::check!(_cmp, V8_Fatal, c"restored_sa.__sigaction_handler.sa_sigaction == &CustomSigprofHandler");
        let _cmp = CmpEQImpl_i32_i32(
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
        string::ctor_0(t_1.p(), c"SamplerTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/libsampler/sampler-unittest.cc".as_ptr(),
                277,
            ),
            unique_ptr_dfef::release({
                *t_4.p() = make_unique_d702();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SamplerTest_RestorePreviousSignalHandlerOnStop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
