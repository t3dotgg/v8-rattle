// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
// Tests of sampler functionalities.
//
// From test/unittests/libsampler/sampler-unittest.cc

use std::ptr;
use crate::imports::{pthread_sigmask, sigaddset, sigemptyset};
use crate::include::v8_context::Context;
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_unwinder::{RegisterState, SampleInfo, StateTag, is_external};
use crate::include::v8_value::Value;
use crate::lib::atomic::AtomicBool;
use crate::lib::memory::{
    UniquePtrSamplerTestAtomicGuardGetBlockingSuccessTest, UniquePtrSamplerTestAtomicGuardGetNonBlockingSuccessTest,
    UniquePtrSamplerTestLibSamplerCollectSampleTest, UniquePtrSamplerTestRestorePreviousSignalHandlerOnStopTest,
    UniquePtrSamplerTestSamplerManagerAddRemoveSamplerTest, UniquePtrSamplerTestSamplerManagerDoesNotReAddTest,
    UniquePtrSamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_fn, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::libsampler::sampler::{AtomicGuard, Sampler, SamplerManager};
use crate::test_::unittests::copies::lib::memory::{make_unique_counting_sampler, make_unique_test_sampler};
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_fn;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSamplingThread {
    pub base: Thread,
    pub sampler: Ptr<Sampler>,
}

rt::derives!(TestSamplingThread, base: Thread);

impl TestSamplingThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    pub const SAMPLER_THREAD_STACK_SIZE: i32 = 64 * 1024;

    #[inline]
    pub unsafe fn construct(&self, sampler: Ptr<Sampler>) {
        Thread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"TestSamplingThread".p(), Self::SAMPLER_THREAD_STACK_SIZE)),
        );
        self.m().vptr = Ptr::new(rt::table!(TEST_SAMPLING_THREAD_VTABLE));
        self.m().sampler = sampler;
    }

    /// Implement Thread::Run().
    #[inline]
    pub unsafe fn run(&self) {
        while self.sampler.is_active() {
            self.sampler.do_sample();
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
    unsafe fn destroy(this: *mut TestSamplingThread) { TestSamplingThread::destroy(&*this) }
}

pub static TEST_SAMPLING_THREAD_VTABLE: rt::Const<(rt::VTable<TestSamplingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestSamplingThreadVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampler {
    pub base: Sampler,
}

rt::derives!(TestSampler, base: Sampler);

impl TestSampler {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestSamplerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Sampler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        Sampler::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(TEST_SAMPLER_VTABLE));
    }

    #[inline]
    pub unsafe fn sample_stack(&self, regs: Ptr<RegisterState>) {
        rt::local!(frames, [Ptr<rt::c_void>; Sampler::MAX_FRAMES_COUNT as usize]);
        let mut sample_info = rt::room!(SampleInfo);
        self.isolate().get_stack_sample(regs, frames.cast(), Sampler::MAX_FRAMES_COUNT as usize, sample_info.p());
        if self.is_counting_samples {
            if matches!(sample_info.vm_state, StateTag::JS) {
                self.m().js_sample_count = self.js_sample_count.wrapping_add(1);
            }
            if is_external(sample_info.vm_state) {
                self.m().external_sample_count = self.external_sample_count.wrapping_add(1);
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
    type_info: ptr::null(),
    slots: TestSamplerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        sample_stack: |p0, p1| unsafe { (*p0).sample_stack(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestApiCallbacks {
    pub _empty: u8,
}

impl TestApiCallbacks {
    #[inline]
    pub unsafe fn getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {}

    pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn setter(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {}

    pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }
}

pub unsafe fn run_sampler(
    env: Local<Context>,
    function: Local<Function>,
    argv: Ptr<Local<Value>>,
    argc: i32,
    min_js_samples: u32,
    min_external_samples: u32,
) {
    // Allocate the sampler on the heap rather than on the stack: when hardware
    // sandboxing is enabled, the main thread's stack is tagged with
    // extension_pkey, which is made read-only inside the SIGPROF signal
    // handler.
    rt::scoped!(unique_ptr<TestSampler, default_delete<TestSampler>>, sampler = make_unique_test_sampler(Isolate::get_current()));
    rt::object!(thread = TestSamplingThread::construct(sampler.get().cast()));
    sampler.start();
    sampler.start_counting_samples();
    thread.start_synchronously();
    loop {
        Ptr::to(&mut function.call(env, Local::from_local_object(env.global()), argc, argv)).to_local_checked();
        if !(sampler.js_sample_count() < min_js_samples || sampler.external_sample_count() < min_external_samples) {
            break;
        }
    }
    sampler.stop();
    thread.join();
}

pub static SAMPLER_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr()));

pub unsafe fn get_function(env: Local<Context>, name: Ptr<i8>) -> Local<Function> {
    Ptr::to(
        &mut env.global().get(
            env,
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), name, NewStringType::Normal, -1))
                    .to_local_checked(),
            ),
        ),
    )
    .to_local_checked()
    .as_function()
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_API_CALLBACKS_TAG: u16 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestLibSamplerCollectSampleTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestLibSamplerCollectSampleTest, base: TestWithContext);

impl SamplerTestLibSamplerCollectSampleTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let func_template = FunctionTemplate::make(
            TestWithIsolate::isolate(self),
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let instance_template = func_template.instance_template();
        let mut accessors = rt::room!(TestApiCallbacks);
        let data = External::make(TestWithIsolate::isolate(self), accessors.p().cast(), TEST_API_CALLBACKS_TAG);
        instance_template.set_native_data_property(
            Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
            Some(TestApiCallbacks::getter_plain),
            Some(TestApiCallbacks::setter_plain),
            Local::from_local_external(data),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        let func = Ptr::to(&mut func_template.get_function(self.context())).to_local_checked();
        let instance = Ptr::to(&mut func.new_instance(self.context())).to_local_checked();
        Ptr::to(&mut self.context().global().set(
            self.context(),
            Local::from_local(TestWithIsolate::new_string(self, c"instance".p())),
            Local::from_local_object(instance),
        ))
        .from_just_move();
        TestWithIsolate::run_js(self, *SAMPLER_TEST_SOURCE.p());
        let function = get_function(self.context(), c"start".p());
        let repeat_count: i32 = 100;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::from_local_integer(Integer::make(TestWithIsolate::isolate(self), repeat_count))];
        run_sampler(self.context(), function, args.p().cast(), arraysize_2!(args), 100, 100);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LibSamplerCollectSample".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 120), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestLibSamplerCollectSampleTest>(TestFactoryImpl::<SamplerTestLibSamplerCollectSampleTest>::new_sampler_test_lib_sampler_collect_sample_test())).0).release().cast())
    };
}

impl SamplerTestLibSamplerCollectSampleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_LIB_SAMPLER_COLLECT_SAMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestLibSamplerCollectSampleTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingSampler {
    pub base: Sampler,
    pub sample_count: i32,
}

rt::derives!(CountingSampler, base: Sampler);

impl CountingSampler {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CountingSamplerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Sampler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        Sampler::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(COUNTING_SAMPLER_VTABLE));
        self.m().sample_count = 0;
    }

    #[inline]
    pub unsafe fn sample_stack(&self, regs: Ptr<RegisterState>) {
        self.m().sample_count = self.sample_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn sample_count(&self) -> i32 { self.sample_count }

    #[inline]
    pub unsafe fn set_active(&self, active: bool) { Sampler::set_active(self, active); }

    #[inline]
    pub unsafe fn set_should_record_sample(&self) { Sampler::set_should_record_sample(self); }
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
    unsafe fn destroy(this: *mut CountingSampler) { CountingSampler::destroy(&*this) }
}

pub static COUNTING_SAMPLER_VTABLE: rt::Const<(rt::VTable<CountingSamplerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CountingSamplerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        sample_stack: |p0, p1| unsafe { (*p0).sample_stack(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerAddRemoveSamplerTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestSamplerManagerAddRemoveSamplerTest, base: TestWithContext);

impl SamplerTestSamplerManagerAddRemoveSamplerTest {
    pub unsafe fn test_body(&self) {
        let manager = SamplerManager::instance();
        rt::object!(sampler1 = CountingSampler::construct(TestWithIsolate::isolate(self)));
        sampler1.set_active(true);
        sampler1.set_should_record_sample();
        check_eq!(0, sampler1.sample_count(), c"0 == sampler1.sample_count()");
        manager.add_sampler(sampler1.cast());
        rt::object!(state = RegisterState::construct());
        manager.do_sample(state);
        check_eq!(1, sampler1.sample_count(), c"1 == sampler1.sample_count()");
        sampler1.set_active(true);
        sampler1.set_should_record_sample();
        manager.remove_sampler(sampler1.cast());
        sampler1.set_active(false);
        manager.do_sample(state);
        check_eq!(1, sampler1.sample_count(), c"1 == sampler1.sample_count()");
    }
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_sampler_manager_add_remove_sampler_test_test_info() {
    *SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SamplerManager_AddRemoveSampler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 167), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestSamplerManagerAddRemoveSamplerTest>(TestFactoryImpl::<SamplerTestSamplerManagerAddRemoveSamplerTest>::new_sampler_test_sampler_manager_add_remove_sampler_test())).0).release().cast())
    };
}

impl SamplerTestSamplerManagerAddRemoveSamplerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_SAMPLER_MANAGER_ADD_REMOVE_SAMPLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestSamplerManagerAddRemoveSamplerTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestSamplerManagerDoesNotReAddTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestSamplerManagerDoesNotReAddTest, base: TestWithContext);

impl SamplerTestSamplerManagerDoesNotReAddTest {
    pub unsafe fn test_body(&self) {
        // Add the same sampler twice, but check we only get one sample for it.
        let manager = SamplerManager::instance();
        rt::object!(sampler1 = CountingSampler::construct(TestWithIsolate::isolate(self)));
        sampler1.set_active(true);
        sampler1.set_should_record_sample();
        manager.add_sampler(sampler1.cast());
        manager.add_sampler(sampler1.cast());
        rt::object!(state = RegisterState::construct());
        manager.do_sample(state);
        check_eq!(1, sampler1.sample_count(), c"1 == sampler1.sample_count()");
        manager.remove_sampler(sampler1.cast());
        sampler1.set_active(false);
    }
}

pub static SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_sampler_manager_does_not_re_add_test_test_info() {
    *SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SamplerManager_DoesNotReAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 189)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 189), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 189), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestSamplerManagerDoesNotReAddTest>(TestFactoryImpl::<SamplerTestSamplerManagerDoesNotReAddTest>::new_sampler_test_sampler_manager_does_not_re_add_test())).0).release().cast())
    };
}

impl SamplerTestSamplerManagerDoesNotReAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_SAMPLER_MANAGER_DOES_NOT_RE_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestSamplerManagerDoesNotReAddTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestAtomicGuardGetNonBlockingSuccessTest, base: TestWithContext);

impl SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    pub unsafe fn test_body(&self) {
        let mut atomic = AtomicBool::from_value(false);
        {
            rt::object!(guard = AtomicGuard::construct(atomic.p(), false));
            check!(guard.is_success(), c"guard.is_success()");
            rt::object!(guard2 = AtomicGuard::construct(atomic.p(), false));
            check!(!guard2.is_success(), c"!guard2.is_success()");
        }
        rt::object!(guard = AtomicGuard::construct(atomic.p(), false));
        check!(guard.is_success(), c"guard.is_success()");
    }
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_atomic_guard_get_non_blocking_success_test_test_info() {
    *SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"AtomicGuard_GetNonBlockingSuccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 205), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestAtomicGuardGetNonBlockingSuccessTest>(TestFactoryImpl::<SamplerTestAtomicGuardGetNonBlockingSuccessTest>::new_sampler_test_atomic_guard_get_non_blocking_success_test())).0).release().cast())
    };
}

impl SamplerTestAtomicGuardGetNonBlockingSuccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_ATOMIC_GUARD_GET_NON_BLOCKING_SUCCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestAtomicGuardGetNonBlockingSuccessTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestAtomicGuardGetBlockingSuccessTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestAtomicGuardGetBlockingSuccessTest, base: TestWithContext);

impl SamplerTestAtomicGuardGetBlockingSuccessTest {
    pub unsafe fn test_body(&self) {
        let mut atomic = AtomicBool::from_value(false);
        {
            rt::object!(guard = AtomicGuard::construct(atomic.p(), true));
            check!(guard.is_success(), c"guard.is_success()");
            rt::object!(guard2 = AtomicGuard::construct(atomic.p(), false));
            check!(!guard2.is_success(), c"!guard2.is_success()");
        }
        rt::object!(guard = AtomicGuard::construct(atomic.p(), true));
        check!(guard.is_success(), c"guard.is_success()");
    }
}

pub static SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sampler_test_atomic_guard_get_blocking_success_test_test_info() {
    *SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"AtomicGuard_GetBlockingSuccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 218)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 218), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestAtomicGuardGetBlockingSuccessTest>(TestFactoryImpl::<SamplerTestAtomicGuardGetBlockingSuccessTest>::new_sampler_test_atomic_guard_get_blocking_success_test())).0).release().cast())
    };
}

impl SamplerTestAtomicGuardGetBlockingSuccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_ATOMIC_GUARD_GET_BLOCKING_SUCCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestAtomicGuardGetBlockingSuccessTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest, base: TestWithContext);

impl SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    pub unsafe fn test_body(&self) {
        rt::local!(old_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, ptr::null_mut::<rt::c_void>(), old_sa.raw() as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &old_sa)"
        );
        for _ in 0..100i32 {
            // Allocate the sampler on the heap rather than on the stack: when hardware
            // sandboxing is enabled, the main thread's stack is tagged with
            // extension_pkey, which is made read-only inside the SIGPROF signal
            // handler.
            rt::scoped!(unique_ptr<CountingSampler, default_delete<CountingSampler>>, sampler = make_unique_counting_sampler(TestWithIsolate::isolate(self)));
            sampler.start();
            rt::object!(thread = SampleAndStopThread::construct(sampler.get().cast()));
            check!(thread.start(), c"thread.Start()");
            thread.join();
            rt::local!(current_sa, sigaction);
            check_eq!(
                0,
                rt::sigaction(27i32, ptr::null_mut::<rt::c_void>(), current_sa.raw() as *mut rt::c_void),
                c"0 == sigaction(27, nullptr, &current_sa)"
            );
            check_eq!(old_sa.sa_flags & 4, current_sa.sa_flags & 4, c"old_sa.sa_flags & 4 == current_sa.sa_flags & 4");
            if (old_sa.sa_flags & 4) != 0 {
                let _cmp = cmp_eq_impl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
                    rt::plain_callback(*old_sa.__sigaction_handler.sa_sigaction()),
                    rt::plain_callback(*current_sa.__sigaction_handler.sa_sigaction()),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"old_sa.__sigaction_handler.sa_sigaction == current_sa.__sigaction_handler.sa_sigaction"
                );
            } else {
                let _cmp = cmp_eq_impl_fn::<unsafe fn(i32)>(
                    rt::plain_callback(old_sa.__sigaction_handler.sa_handler),
                    rt::plain_callback(current_sa.__sigaction_handler.sa_handler),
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

pub static SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_stop_sampler_while_signal_pending_does_not_crash_test_test_info() {
    *SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StopSamplerWhileSignalPendingDoesNotCrash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 231)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 231), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest>(TestFactoryImpl::<SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest>::new_sampler_test_stop_sampler_while_signal_pending_does_not_crash_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleAndStopThread {
    pub base: Thread,
    pub sampler: Ptr<Sampler>,
}

rt::derives!(SampleAndStopThread, base: Thread);

impl SampleAndStopThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, sampler: Ptr<Sampler>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"SampleAndStopThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(SAMPLE_AND_STOP_THREAD_VTABLE));
        self.m().sampler = sampler;
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.sampler.do_sample();
        self.sampler.do_sample();
        self.sampler.stop();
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
    unsafe fn destroy(this: *mut SampleAndStopThread) { SampleAndStopThread::destroy(&*this) }
}

pub static SAMPLE_AND_STOP_THREAD_VTABLE: rt::Const<(rt::VTable<SampleAndStopThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SampleAndStopThreadVtable {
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

impl SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_STOP_SAMPLER_WHILE_SIGNAL_PENDING_DOES_NOT_CRASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestStopSamplerWhileSignalPendingDoesNotCrashTestVtable {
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

pub unsafe fn custom_sigprof_handler_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
    custom_sigprof_handler(p0, Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn custom_sigprof_handler(signal: i32, info: Ptr<siginfo_t>, context: Ptr<rt::c_void>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerTestRestorePreviousSignalHandlerOnStopTest {
    pub base: TestWithContext,
}

rt::derives!(SamplerTestRestorePreviousSignalHandlerOnStopTest, base: TestWithContext);

impl SamplerTestRestorePreviousSignalHandlerOnStopTest {
    pub unsafe fn test_body(&self) {
        rt::local!(original_sa, sigaction);
        rt::local!(custom_sa, sigaction);
        *custom_sa.__sigaction_handler.sa_sigaction().m() =
            rt::c_callback(Some(custom_sigprof_handler_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(custom_sa.sa_mask.p().raw());
        custom_sa.m().sa_flags = 4;
        check_eq!(
            0,
            rt::sigaction(27i32, custom_sa.raw() as *mut rt::c_void, original_sa.raw() as *mut rt::c_void),
            c"0 == sigaction(27, &custom_sa, &original_sa)"
        );
        // Allocate the samplers on the heap rather than on the stack: when hardware
        // sandboxing is enabled, the main thread's stack is tagged with
        // extension_pkey, which is made read-only inside the SIGPROF signal
        // handler.
        rt::scoped!(unique_ptr<CountingSampler, default_delete<CountingSampler>>, sampler1 = make_unique_counting_sampler(TestWithIsolate::isolate(self)));
        rt::scoped!(unique_ptr<CountingSampler, default_delete<CountingSampler>>, sampler2 = make_unique_counting_sampler(TestWithIsolate::isolate(self)));
        sampler1.start();
        rt::local!(active_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, ptr::null_mut::<rt::c_void>(), active_sa.raw() as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &active_sa)"
        );
        let _cmp = cmp_ne_impl_fn(
            rt::plain_callback(*active_sa.__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler_plain),
        );
        rt::check!(_cmp, v8_fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        sampler2.start();
        // Block SIGPROF while calling do_sample() on both samplers so the second call
        // deterministically coalesces with the first in-flight signal, then unblock
        // SIGPROF and verify that the single signal samples both samplers.
        rt::local!(sigprof_set, __sigset_t);
        rt::local!(old_sigset, __sigset_t);
        sigemptyset(sigprof_set.raw());
        sigaddset(sigprof_set.raw(), 27);
        check_eq!(
            0,
            pthread_sigmask(0, sigprof_set.raw(), old_sigset.raw()),
            c"0 == pthread_sigmask(0, &sigprof_set, &old_sigset)"
        );
        sampler1.do_sample();
        sampler2.do_sample();
        check_eq!(0, sampler1.sample_count(), c"0 == sampler1->sample_count()");
        check_eq!(0, sampler2.sample_count(), c"0 == sampler2->sample_count()");
        check_eq!(
            0,
            pthread_sigmask(2, old_sigset.raw(), ptr::null_mut()),
            c"0 == pthread_sigmask(2, &old_sigset, nullptr)"
        );
        check_eq!(1, sampler1.sample_count(), c"1 == sampler1->sample_count()");
        check_eq!(1, sampler2.sample_count(), c"1 == sampler2->sample_count()");
        sampler1.stop();
        check_eq!(
            0,
            rt::sigaction(27i32, ptr::null_mut::<rt::c_void>(), active_sa.raw() as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &active_sa)"
        );
        let _cmp = cmp_ne_impl_fn(
            rt::plain_callback(*active_sa.__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler_plain),
        );
        rt::check!(_cmp, v8_fatal, c"active_sa.__sigaction_handler.sa_sigaction != &CustomSigprofHandler");
        sampler2.stop();
        rt::local!(restored_sa, sigaction);
        check_eq!(
            0,
            rt::sigaction(27i32, ptr::null_mut::<rt::c_void>(), restored_sa.raw() as *mut rt::c_void),
            c"0 == sigaction(27, nullptr, &restored_sa)"
        );
        check_eq!(4, restored_sa.sa_flags & 4, c"4 == restored_sa.sa_flags & 4");
        let _cmp = cmp_eq_impl_fn::<unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)>(
            rt::plain_callback(*restored_sa.__sigaction_handler.sa_sigaction()),
            Some(custom_sigprof_handler_plain),
        );
        rt::check!(_cmp, v8_fatal, c"restored_sa.__sigaction_handler.sa_sigaction == &CustomSigprofHandler");
        check_eq!(
            0,
            rt::sigaction(27i32, original_sa.raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>()),
            c"0 == sigaction(27, &original_sa, nullptr)"
        );
    }
}

pub static SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_sampler_test_restore_previous_signal_handler_on_stop_test_test_info() {
    *SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SamplerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RestorePreviousSignalHandlerOnStop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 277), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/libsampler/sampler-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSamplerTestRestorePreviousSignalHandlerOnStopTest>(TestFactoryImpl::<SamplerTestRestorePreviousSignalHandlerOnStopTest>::new_sampler_test_restore_previous_signal_handler_on_stop_test())).0).release().cast())
    };
}

impl SamplerTestRestorePreviousSignalHandlerOnStopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAMPLER_TEST_RESTORE_PREVIOUS_SIGNAL_HANDLER_ON_STOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: SamplerTestRestorePreviousSignalHandlerOnStopTestVtable {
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
