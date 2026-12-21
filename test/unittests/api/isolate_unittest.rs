// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/isolate-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_initialization;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{CrashKeyId, CrashKeySize};
use crate::include::v8_context::{BackupIncumbentScope, Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, MemoryPressureLevel};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_platform::{Task, TaskPriority};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function_4, function_5};
use crate::lib::map::MultimapString;
use crate::lib::memory::{
    UniquePtrIncumbentContextTestBasicTest, UniquePtrIsolateTestCrashKeyCallbacksWorkerThreadTest,
    UniquePtrIsolateTestDebugTraceMaxLengthTest, UniquePtrIsolateTestDebugTraceMinimalTest,
    UniquePtrIsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest,
    UniquePtrIsolateTestIntentionalOomArrayFillCrashKeyTest,
    UniquePtrIsolateTestMemoryPressureNotificationBackgroundTest,
    UniquePtrIsolateTestMemoryPressureNotificationForegroundTest, UniquePtrIsolateTestSetAddCrashKeyCallbackTest,
    UniquePtrTestWithPlatformIsolateCrashKeysTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, string,
};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::execution::isolate;
use crate::src::heap::scavenger::ScopedFullHeapCrashKey;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_361_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void_ptrrtcvoid;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_isolate_scope_mixin, get_type_id_test_with_platform_with_default_platform_mixin,
};
use crate::test_::unittests::test_utils::{CountersMode, CrashKeyStore, IsolateWrapper, TestWithIsolate, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_false_2, assert_true,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_le, expect_le_2, expect_streq, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::FormatForComparisonStr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
    pub semaphore: Ptr<Semaphore>,
}

rt::derives!(MemoryPressureTask, base: Task);

impl MemoryPressureTask {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, semaphore: Ptr<Semaphore>) -> Self {
        let mut this = Self { base: Task::new(), isolate, semaphore };
        this.vptr = Ptr::new(rt::table!(MEMORY_PRESSURE_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MemoryPressureTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Task::destroy(self); }

    /// v8::Task implementation.
    #[inline]
    pub unsafe fn run(&self) {
        self.isolate.memory_pressure_notification(MemoryPressureLevel::Critical);
        self.semaphore.signal();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureTaskVtable {
    pub destroy: unsafe fn(*mut MemoryPressureTask),
    pub delete: unsafe fn(*mut MemoryPressureTask),
    pub run: unsafe fn(*mut MemoryPressureTask),
}

pub static MEMORY_PRESSURE_TASK_VTABLE: rt::Const<(rt::VTable<MemoryPressureTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryPressureTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Check that triggering a memory pressure notification on the isolate thread
/// doesn't request a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationForegroundTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestMemoryPressureNotificationForegroundTest, base: TestWithIsolate);

impl IsolateTestMemoryPressureNotificationForegroundTest {
    pub unsafe fn test_body(&self) {
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        assert_false!(
            i_isolate.stack_guard().check_gc(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate->stack_guard()->CheckGC()",
            57
        );
        self.isolate().memory_pressure_notification(MemoryPressureLevel::Critical);
        assert_false_2!(
            i_isolate.stack_guard().check_gc(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate->stack_guard()->CheckGC()",
            59
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemoryPressureNotificationForeground".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 53)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 53), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 53), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestMemoryPressureNotificationForegroundTest>(TestFactoryImpl::<IsolateTestMemoryPressureNotificationForegroundTest>::new_isolate_test_memory_pressure_notification_foreground_test())).0).release().cast())
    };
}

impl IsolateTestMemoryPressureNotificationForegroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_FOREGROUND_TEST_VTABLE));
        // Check that triggering a memory pressure notification on the isolate thread
        // doesn't request a GC interrupt.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationForegroundTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest),
    pub delete: unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest),
    pub set_up: unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest),
    pub tear_down: unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest),
    pub test_body: unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest),
    pub setup:
        unsafe fn(*mut IsolateTestMemoryPressureNotificationForegroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_FOREGROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestMemoryPressureNotificationForegroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestMemoryPressureNotificationForegroundTestVtable {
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

/// Check that triggering a memory pressure notification on an background thread
/// requests a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationBackgroundTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestMemoryPressureNotificationBackgroundTest, base: TestWithIsolate);

impl IsolateTestMemoryPressureNotificationBackgroundTest {
    pub unsafe fn test_body(&self) {
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::object!(semaphore = Semaphore::construct(0));
        V8::get_current_platform().post_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<MemoryPressureTask, default_delete<MemoryPressureTask>>>(
                    MemoryPressureTask::new(self.isolate(), semaphore),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_361_VALUE.p() }),
        );
        semaphore.wait();
        assert_true!(
            i_isolate.stack_guard().check_gc(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate->stack_guard()->CheckGC()",
            76
        );
        pump_message_loop(V8::get_current_platform(), self.isolate(), MessageLoopBehavior::DoNotWait);
    }
}

pub static ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_memory_pressure_notification_background_test_test_info() {
    *ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemoryPressureNotificationBackground".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 64), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestMemoryPressureNotificationBackgroundTest>(TestFactoryImpl::<IsolateTestMemoryPressureNotificationBackgroundTest>::new_isolate_test_memory_pressure_notification_background_test())).0).release().cast())
    };
}

impl IsolateTestMemoryPressureNotificationBackgroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_VTABLE));
        // Check that triggering a memory pressure notification on an background thread
        // requests a GC interrupt.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationBackgroundTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest),
    pub delete: unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest),
    pub set_up: unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest),
    pub tear_down: unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest),
    pub test_body: unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest),
    pub setup:
        unsafe fn(*mut IsolateTestMemoryPressureNotificationBackgroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestMemoryPressureNotificationBackgroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestMemoryPressureNotificationBackgroundTestVtable {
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

/// Check that Isolate::get_incumbent_context() returns the correct one in basic
/// scenarios.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTestBasicTest {
    pub base: TestWithIsolate,
}

rt::derives!(IncumbentContextTestBasicTest, base: TestWithIsolate);

impl IncumbentContextTestBasicTest {
    pub unsafe fn test_body(&self) {
        let str_ = move |s: Ptr<i8>| {
            Ptr::to(&mut String::new_from_utf8(self.isolate(), s, NewStringType::Normal, -1)).to_local_checked()
        };
        let run = move |context: Local<Context>, script: Ptr<i8>| -> Local<Value> {
            rt::object!(scope = ContextScope::construct(context));
            Ptr::to(
                &mut Ptr::to(&mut Script::compile(context, str_(script), Ptr::null())).to_local_checked().run(context),
            )
            .to_local_checked()
        };
        // Set up the test environment; three contexts with getIncumbentGlobal()
        // function.
        let get_incumbent_global = FunctionTemplate::make(
            self.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                let incumbent_context = info.get_isolate().get_incumbent_context();
                Ptr::to(&mut info.get_return_value()).set_local(incumbent_context.global());
            }),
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
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_isolate(
            self.isolate(),
            c"getIncumbentGlobal".p(),
            Local::<Data>::from_local_function_template(get_incumbent_global),
            NONE,
        );
        let context_a = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context_b = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context_c = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let global_a = context_a.global();
        let global_b = context_b.global();
        let global_c = context_c.global();
        let security_token: Local<String> = str_(c"security_token".p());
        context_a.set_security_token(Local::from_local(security_token));
        context_b.set_security_token(Local::from_local(security_token));
        context_c.set_security_token(Local::from_local(security_token));
        global_a.set(context_a, Local::from_local(str_(c"b".p())), Local::from_local_object(global_b)).to_checked();
        global_b.set(context_b, Local::from_local(str_(c"c".p())), Local::from_local_object(global_c)).to_checked();
        // Test scenario 2: A -> B -> C, then the incumbent is C.
        run(context_a, c"funcA = function() { return b.funcB(); }".p());
        run(context_b, c"funcB = function() { return c.getIncumbentGlobal(); }".p());
        // Without BackupIncumbentScope.
        expect_eq!(
            global_b.p(),
            Ptr::to(&mut run(context_a, c"funcA()".p())),
            Local<Object>,
            Local<Value>,
            c"global_b",
            c"Run(context_a, \"funcA()\")",
            c"../../test/unittests/api/isolate-unittest.cc",
            126
        );
        {
            // With BackupIncumbentScope.
            rt::object!(backup_incumbent = BackupIncumbentScope::construct(context_a));
            expect_eq_2!(
                global_b.p(),
                Ptr::to(&mut run(context_a, c"funcA()".p())),
                Local<Object>,
                Local<Value>,
                c"global_b",
                c"Run(context_a, \"funcA()\")",
                c"../../test/unittests/api/isolate-unittest.cc",
                130
            );
        }
        // Test scenario 2: A -> B -> C -> C, then the incumbent is C.
        run(context_a, c"funcA = function() { return b.funcB(); }".p());
        run(context_b, c"funcB = function() { return c.funcC(); }".p());
        run(context_c, c"funcC = function() { return getIncumbentGlobal(); }".p());
        // Without BackupIncumbentScope.
        expect_eq!(
            global_c.p(),
            Ptr::to(&mut run(context_a, c"funcA()".p())),
            Local<Object>,
            Local<Value>,
            c"global_c",
            c"Run(context_a, \"funcA()\")",
            c"../../test/unittests/api/isolate-unittest.cc",
            138
        );
        // With BackupIncumbentScope.
        rt::object!(backup_incumbent = BackupIncumbentScope::construct(context_a));
        expect_eq_2!(
            global_c.p(),
            Ptr::to(&mut run(context_a, c"funcA()".p())),
            Local<Object>,
            Local<Value>,
            c"global_c",
            c"Run(context_a, \"funcA()\")",
            c"../../test/unittests/api/isolate-unittest.cc",
            142
        );
    }
}

pub static INCUMBENT_CONTEXT_TEST_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_incumbent_context_test_basic_test_test_info() {
    *INCUMBENT_CONTEXT_TEST_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IncumbentContextTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Basic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIncumbentContextTestBasicTest>(
                    TestFactoryImpl::<IncumbentContextTestBasicTest>::new_incumbent_context_test_basic_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IncumbentContextTestBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INCUMBENT_CONTEXT_TEST_BASIC_TEST_VTABLE));
        // Check that Isolate::get_incumbent_context() returns the correct one in basic
        // scenarios.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTestBasicTestVtable {
    pub destroy: unsafe fn(*mut IncumbentContextTestBasicTest),
    pub delete: unsafe fn(*mut IncumbentContextTestBasicTest),
    pub set_up: unsafe fn(*mut IncumbentContextTestBasicTest),
    pub tear_down: unsafe fn(*mut IncumbentContextTestBasicTest),
    pub test_body: unsafe fn(*mut IncumbentContextTestBasicTest),
    pub setup: unsafe fn(*mut IncumbentContextTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCUMBENT_CONTEXT_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<IncumbentContextTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncumbentContextTestBasicTestVtable {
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

rt::thread_local! { pub static CRASH_KEYS: MultimapString => |this: Ptr<MultimapString>| unsafe {
    this.construct();
    rt::at_thread_exit!(this);
}; }

pub unsafe fn crash_key_callback(id: CrashKeyId, value: Ptr<string>) {
    CRASH_KEYS.p().insert_crash_key_id(Ptr::to(&mut rt::scoped(pair::with_u1_ref_2(id, value)).0));
}

pub unsafe fn crash_key_callback_plain(p0: i32, p1: *const string) {
    crash_key_callback(CrashKeyId::from_raw(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestSetAddCrashKeyCallbackTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestSetAddCrashKeyCallbackTest, base: TestWithIsolate);

impl IsolateTestSetAddCrashKeyCallbackTest {
    pub unsafe fn test_body(&self) {
        CRASH_KEYS.p().clear();
        self.isolate().set_add_crash_key_callback(Some(crash_key_callback_plain));
        expect_true_2!(
            CRASH_KEYS.p().empty(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"crash_keys.empty()",
            157
        );
    }
}

pub static ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_set_add_crash_key_callback_test_test_info() {
    *ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetAddCrashKeyCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 152), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestSetAddCrashKeyCallbackTest>(TestFactoryImpl::<IsolateTestSetAddCrashKeyCallbackTest>::new_isolate_test_set_add_crash_key_callback_test())).0).release().cast())
    };
}

impl IsolateTestSetAddCrashKeyCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestSetAddCrashKeyCallbackTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest),
    pub delete: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest),
    pub set_up: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest),
    pub tear_down: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest),
    pub test_body: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest),
    pub setup: unsafe fn(*mut IsolateTestSetAddCrashKeyCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestSetAddCrashKeyCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestSetAddCrashKeyCallbackTestVtable {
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
pub struct TestWithPlatformIsolateCrashKeysTest {
    pub base: TestWithPlatform,
}

rt::derives!(TestWithPlatformIsolateCrashKeysTest, base: TestWithPlatform);

impl TestWithPlatformIsolateCrashKeysTest {
    pub unsafe fn test_body(&self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = isolate_wrapper.i_isolate();
        let heap = i_isolate.heap_mut();
        let mut expected_keys_count: usize = 3;
        rt::object!(string, mut main_isolate_address = crash_key_store.value_for_key(Ptr::to(&mut rt::scoped(string::with_value(c"v8_isolate_address".p(), rt::zeroed!(allocator<i8>))).0)));
        expect_true!(
            main_isolate_address.starts_with_str(c"0x".p()),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"main_isolate_address.starts_with(\"0x\")",
            169
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8_ro_space_firstpage_address".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.live().starts_with_str(c"0x".p())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/api/isolate-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"crash_key_store.ValueForKey(\"v8_ro_space_firstpage_address\") .starts_with(\"0x\")".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        171,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8_old_space_firstpage_address".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.live().starts_with_str(c"0x".p())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/api/isolate-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"crash_key_store.ValueForKey(\"v8_old_space_firstpage_address\") .starts_with(\"0x\")".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        173,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        if i_isolate.snapshot_available() {
            expected_keys_count = expected_keys_count.wrapping_add(2);
            expect_true!(
                crash_key_store.has_key(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"v8_snapshot_checksum_calculated".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"crash_key_store.HasKey(\"v8_snapshot_checksum_calculated\")",
                176
            );
            expect_true_2!(
                crash_key_store.has_key(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"v8_snapshot_checksum_expected".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"crash_key_store.HasKey(\"v8_snapshot_checksum_expected\")",
                177
            );
        }
        if heap.code_range_base() != 0 {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8_code_range_base_address".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.live().starts_with_str(c"0x".p())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/api/isolate-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"crash_key_store.ValueForKey(\"v8_code_range_base_address\") .starts_with(\"0x\")".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        183,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        if !heap.code_space().first_page_mut().is_null() {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8_code_space_firstpage_address".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.live().starts_with_str(c"0x".p())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/api/isolate-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"crash_key_store.ValueForKey(\"v8_code_space_firstpage_address\") .starts_with(\"0x\")".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        188,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        expect_eq!(
            expected_keys_count.p(),
            Ptr::to(&mut crash_key_store.size()),
            usize,
            usize,
            c"expected_keys_count",
            c"crash_key_store.size()",
            c"../../test/unittests/api/isolate-unittest.cc",
            190
        );
        // A secondary Isolate must not overwrite the main Isolate's crash keys, and
        // concurrent Scavenge scopes only clear "dump-type" when the last scope
        // exits.
        {
            rt::object!(worker_isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8_isolate_address".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    EqHelper::compare_string(
                        gtest_ar.p(),
                        c"main_isolate_address".p(),
                        c"crash_key_store.ValueForKey(\"v8_isolate_address\")".p(),
                        main_isolate_address.p(),
                        t_2.live(),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            198,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(main_scavenge = ScopedFullHeapCrashKey::construct());
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        *t.p().m() = string::with_value(c"dump-type".p(), rt::zeroed!(allocator<i8>));
                        rt::temp!(t_2, string);
                        crash_key_store.value_for_key(t_2.p(), t.live());
                        EqHelper::compare::<[i8; 5], string, ()>(
                            gtest_ar.p(),
                            c"\"heap\"".p(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".p(),
                            Ptr::new(rt::literal(b"heap\0")),
                            t_2.live(),
                        );
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".p(),
                                202,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(worker_scavenge = ScopedFullHeapCrashKey::construct());
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        *t.p().m() = string::with_value(c"dump-type".p(), rt::zeroed!(allocator<i8>));
                        rt::temp!(t_2, string);
                        crash_key_store.value_for_key(t_2.p(), t.live());
                        EqHelper::compare::<[i8; 5], string, ()>(
                            gtest_ar.p(),
                            c"\"heap\"".p(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".p(),
                            Ptr::new(rt::literal(b"heap\0")),
                            t_2.live(),
                        );
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".p(),
                                205,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"dump-type".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    EqHelper::compare::<[i8; 5], string, ()>(
                        gtest_ar.p(),
                        c"\"heap\"".p(),
                        c"crash_key_store.ValueForKey(\"dump-type\")".p(),
                        Ptr::new(rt::literal(b"heap\0")),
                        t_2.live(),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            207,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
                rt::temp!(t, string);
                *t.p().m() = string::with_value(c"dump-type".p(), rt::zeroed!(allocator<i8>));
                rt::temp!(t_2, string);
                crash_key_store.value_for_key(t_2.p(), t.live());
                EqHelper::compare::<_, string, ()>(
                    gtest_ar.p(),
                    c"\"\"".p(),
                    c"crash_key_store.ValueForKey(\"dump-type\")".p(),
                    a,
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".p(),
                        209,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Deprecated per-Isolate callback is ignored (no-op).
        CRASH_KEYS.p().clear();
        isolate_wrapper.isolate().set_add_crash_key_callback(Some(crash_key_callback_plain));
        expect_true_2!(
            CRASH_KEYS.p().empty(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"crash_keys.empty()",
            217
        );
    }
}

pub static TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_with_platform_isolate_crash_keys_test_test_info() {
    *TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TestWithPlatform".p(), rt::zeroed!(allocator<i8>))).0), c"IsolateCrashKeys".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 160)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 160), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTestWithPlatformIsolateCrashKeysTest>(TestFactoryImpl::<TestWithPlatformIsolateCrashKeysTest>::new_test_with_platform_isolate_crash_keys_test())).0).release().cast())
    };
}

impl TestWithPlatformIsolateCrashKeysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformIsolateCrashKeysTestVtable {
    pub destroy: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest),
    pub delete: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest),
    pub set_up: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest),
    pub tear_down: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest),
    pub test_body: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest),
    pub setup: unsafe fn(*mut TestWithPlatformIsolateCrashKeysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestWithPlatformIsolateCrashKeysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithPlatformIsolateCrashKeysTestVtable {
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
pub struct IsolateTestDebugTraceMinimalTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestDebugTraceMinimalTest, base: TestWithIsolate);

impl IsolateTestDebugTraceMinimalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let print_stack = FunctionTemplate::make(
            self.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                let i_isolate = info.get_isolate().cast::<isolate::Isolate>();
                i_isolate.report_stack_as_crash_key();
            }),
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
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        context
            .global()
            .set(
                context,
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(self.isolate(), c"printStack".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
                Local::from_local_function(Ptr::to(&mut print_stack.get_function(context)).to_local_checked()),
            )
            .check();
        let script_src = c"function f3() { return printStack(); }\nfunction f2() { return f3(); }\nfunction f1() { return f2(); }\nf1();".p();
        let source = Ptr::to(&mut String::new_from_utf8(self.isolate(), script_src, NewStringType::Normal, -1))
            .to_local_checked();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(self.isolate(), c"test.js".p(), NewStringType::Normal, -1))
                        .to_local_checked()
                ),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let script = Ptr::to(&mut Script::compile(context, source, origin)).to_local_checked();
        Ptr::to(&mut script.run(context)).to_local_checked();
        expect_true!(
            crash_key_store.has_key(Ptr::to(
                &mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0
            )),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"crash_key_store.HasKey(\"v8-oom-stack\")",
            252
        );
        rt::object!(string, mut output = crash_key_store.value_for_key(Ptr::to(&mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0)));
        let expected_output = c"f3 in test.js\nf2 in =\nf1 in =\n<none> in =\n$\n".p();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, Ptr<i8>, FormatForComparisonStr>(c"output".p(), c"expected_output".p(), output.p(), expected_output.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/isolate-unittest.cc".p(),
                    260,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_debug_trace_minimal_test_test_info() {
    *ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DebugTraceMinimal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    220,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                220,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                220,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIsolateTestDebugTraceMinimalTest>(
                    TestFactoryImpl::<IsolateTestDebugTraceMinimalTest>::new_isolate_test_debug_trace_minimal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IsolateTestDebugTraceMinimalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDebugTraceMinimalTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestDebugTraceMinimalTest),
    pub delete: unsafe fn(*mut IsolateTestDebugTraceMinimalTest),
    pub set_up: unsafe fn(*mut IsolateTestDebugTraceMinimalTest),
    pub tear_down: unsafe fn(*mut IsolateTestDebugTraceMinimalTest),
    pub test_body: unsafe fn(*mut IsolateTestDebugTraceMinimalTest),
    pub setup: unsafe fn(*mut IsolateTestDebugTraceMinimalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestDebugTraceMinimalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestDebugTraceMinimalTestVtable {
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
pub struct IsolateTestDebugTraceMaxLengthTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestDebugTraceMaxLengthTest, base: TestWithIsolate);

impl IsolateTestDebugTraceMaxLengthTest {
    pub unsafe fn test_body(&self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let print_stack = FunctionTemplate::make(
            self.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                let i_isolate = info.get_isolate().cast::<isolate::Isolate>();
                i_isolate.report_stack_as_crash_key();
            }),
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
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        context
            .global()
            .set(
                context,
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(self.isolate(), c"printStack".p(), NewStringType::Normal, -1))
                        .to_local_checked(),
                ),
                Local::from_local_function(Ptr::to(&mut print_stack.get_function(context)).to_local_checked()),
            )
            .check();
        // Build a deep stack with long function names to exceed the 1024-byte cap.
        rt::scoped!(
            string,
            script_src =
                string::with_value(c"function leaf() { return printStack(); }\n".p(), rt::zeroed!(allocator<i8>))
        );
        let frame_count: i32 = 40;
        rt::scoped!(string, callee = string::with_value(c"leaf".p(), rt::zeroed!(allocator<i8>)));
        for i in 0..frame_count {
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), i);
                rt::object!(string, t_2 = add_str(c"fn_".p(), t.live()));
                rt::scoped!(string, t_3 = string::with_n(60, b'a' as i8, rt::zeroed!(allocator<i8>)));
                add_string_string(name.p(), t_2, t_3.p());
            }
            let _name = rt::guard(name.p());
            {
                rt::object!(string, t = add_str_copy(c"function ".p(), name.p()));
                rt::object!(string, t_2 = add_string(t, c"() { return ".p()));
                rt::object!(string, t_3 = add_string_string_copy(t_2, callee.p()));
                rt::object!(string, t_4 = add_string(t_3, c"(); }\n".p()));
                script_src.add_assign(t_4);
            }
            callee.assign_str_str_2(name.p());
        }
        {
            rt::object!(string, t = add_string_copy(callee.p(), c"();".p()));
            script_src.add_assign(t);
        }
        let source = Ptr::to(&mut String::new_from_utf8(self.isolate(), script_src.c_str(), NewStringType::Normal, -1))
            .to_local_checked();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(
                    Ptr::to(&mut String::new_from_utf8(self.isolate(), c"test.js".p(), NewStringType::Normal, -1))
                        .to_local_checked()
                ),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let script = Ptr::to(&mut Script::compile(context, source, origin)).to_local_checked();
        Ptr::to(&mut script.run(context)).to_local_checked();
        expect_true!(
            crash_key_store.has_key(Ptr::to(
                &mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0
            )),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"crash_key_store.HasKey(\"v8-oom-stack\")",
            300
        );
        rt::object!(string, mut output = crash_key_store.value_for_key(Ptr::to(&mut rt::scoped(string::with_value(c"v8-oom-stack".p(), rt::zeroed!(allocator<i8>))).0)));
        // The reported stack trace is only cut off between frames but not in the
        // middle, so we should exceed the 1024 bytes. However, limit this to at most
        // 100 bytes (60 bytes function name + some space for file name/etc.).
        // The full stack trace has over 3000 characters.
        expect_le!(
            MAX_LENGTH_STATIC.p(),
            Ptr::to(&mut output.size()),
            c"kMaxLength",
            c"output.size()",
            c"../../test/unittests/api/isolate-unittest.cc",
            307
        );
        expect_le_2!(
            Ptr::to(&mut output.size()),
            Ptr::to(&mut (1024 + 100)),
            c"output.size()",
            c"kMaxLength + 100u",
            c"../../test/unittests/api/isolate-unittest.cc",
            308
        );
    }
}

pub static ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_debug_trace_max_length_test_test_info() {
    *ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DebugTraceMaxLength".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    263,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                263,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".p(),
                263,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIsolateTestDebugTraceMaxLengthTest>(
                    TestFactoryImpl::<IsolateTestDebugTraceMaxLengthTest>::new_isolate_test_debug_trace_max_length_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// The reported stack trace is only cut off between frames but not in the
/// middle, so we should exceed the 1024 bytes. However, limit this to at most
/// 100 bytes (60 bytes function name + some space for file name/etc.).
/// The full stack trace has over 3000 characters.
pub const MAX_LENGTH: usize = 1024;

pub static MAX_LENGTH_STATIC: rt::Const<usize> = rt::Const::new(MAX_LENGTH);

impl IsolateTestDebugTraceMaxLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDebugTraceMaxLengthTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest),
    pub delete: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest),
    pub set_up: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest),
    pub tear_down: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest),
    pub test_body: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest),
    pub setup: unsafe fn(*mut IsolateTestDebugTraceMaxLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestDebugTraceMaxLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestDebugTraceMaxLengthTestVtable {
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
pub struct WorkerCrashKeyThread {
    pub base: Thread,
}

rt::derives!(WorkerCrashKeyThread, base: Thread);

impl WorkerCrashKeyThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"WorkerCrashKeyThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(WORKER_CRASH_KEY_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let context = Context::make(
                worker_isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let i_worker_isolate = worker_isolate.cast::<isolate::Isolate>();
            expect_true!(
                V8::has_crash_key_callbacks(),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"internal::V8::HasCrashKeyCallbacks()",
                331
            );
            expect_true!(
                i_worker_isolate.has_crash_key_string_callbacks(),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"i_worker_isolate->HasCrashKeyStringCallbacks()",
                332
            );
            let key = i_worker_isolate.allocate_crash_key_string(c"v8-worker-crash-key".p(), CrashKeySize::Size64);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_ptrrtcvoid(c"nullptr".p(), c"key".p(), Ptr::to(&mut Ptr::null()), key.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            335,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i_worker_isolate.set_crash_key_string(key, string_view::of(c"first-value"));
            i_worker_isolate.set_crash_key_string(key, string_view::of(c"updated-from-worker"));
            V8::add_crash_key(c"v8-direct-crash-key".p(), CrashKeySize::Size32, string_view::of(c"direct-value"));
        }
        worker_isolate.dispose();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCrashKeyThreadVtable {
    pub destroy: unsafe fn(*mut WorkerCrashKeyThread),
    pub delete: unsafe fn(*mut WorkerCrashKeyThread),
    pub run: unsafe fn(*mut WorkerCrashKeyThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WorkerCrashKeyThread),
    pub dispatch: unsafe fn(*mut WorkerCrashKeyThread),
}

impl rt::Destroy for WorkerCrashKeyThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerCrashKeyThread) { WorkerCrashKeyThread::destroy(&*this) }
}

pub static WORKER_CRASH_KEY_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerCrashKeyThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkerCrashKeyThreadVtable {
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
pub struct IsolateTestCrashKeyCallbacksWorkerThreadTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestCrashKeyCallbacksWorkerThreadTest, base: TestWithIsolate);

impl IsolateTestCrashKeyCallbacksWorkerThreadTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(crash_key_store = CrashKeyStore::construct());
            rt::object!(worker_thread = WorkerCrashKeyThread::construct());
            self.i_isolate().main_thread_local_heap().execute_main_thread_while_parked(
                IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure { worker_thread },
            );
            expect_true!(
                crash_key_store.has_key(Ptr::to(
                    &mut rt::scoped(string::with_value(c"v8-worker-crash-key".p(), rt::zeroed!(allocator<i8>))).0
                )),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"crash_key_store.HasKey(\"v8-worker-crash-key\")",
                356
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8-worker-crash-key".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    EqHelper::compare::<[i8; 20], string, ()>(
                        gtest_ar.p(),
                        c"\"updated-from-worker\"".p(),
                        c"crash_key_store.ValueForKey(\"v8-worker-crash-key\")".p(),
                        Ptr::new(rt::literal(b"updated-from-worker\0")),
                        t_2.live(),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            358,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_true!(
                crash_key_store.has_key(Ptr::to(
                    &mut rt::scoped(string::with_value(c"v8-direct-crash-key".p(), rt::zeroed!(allocator<i8>))).0
                )),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"crash_key_store.HasKey(\"v8-direct-crash-key\")",
                359
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                *t.p().m() = string::with_value(c"v8-direct-crash-key".p(), rt::zeroed!(allocator<i8>));
                rt::temp!(t_2, string);
                crash_key_store.value_for_key(t_2.p(), t.live());
                EqHelper::compare::<[i8; 13], string, ()>(
                    gtest_ar.p(),
                    c"\"direct-value\"".p(),
                    c"crash_key_store.ValueForKey(\"v8-direct-crash-key\")".p(),
                    Ptr::new(rt::literal(b"direct-value\0")),
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".p(),
                        361,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            V8::has_crash_key_callbacks(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i::V8::HasCrashKeyCallbacks()",
            363
        );
        expect_false_2!(
            self.i_isolate().has_crash_key_string_callbacks(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate()->HasCrashKeyStringCallbacks()",
            364
        );
    }
}

pub static ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_crash_key_callbacks_worker_thread_test_test_info() {
    *ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrashKeyCallbacksWorkerThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 347), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestCrashKeyCallbacksWorkerThreadTest>(TestFactoryImpl::<IsolateTestCrashKeyCallbacksWorkerThreadTest>::new_isolate_test_crash_key_callbacks_worker_thread_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure {
    pub worker_thread: Ptr<WorkerCrashKeyThread>,
}

impl IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        check!(self.worker_thread.start(), c"worker_thread.Start()");
        self.worker_thread.join();
    }
}

impl IsolateTestCrashKeyCallbacksWorkerThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestCrashKeyCallbacksWorkerThreadTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest),
    pub delete: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest),
    pub set_up: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest),
    pub tear_down: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest),
    pub test_body: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest),
    pub setup: unsafe fn(*mut IsolateTestCrashKeyCallbacksWorkerThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestCrashKeyCallbacksWorkerThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestCrashKeyCallbacksWorkerThreadTestVtable {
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
pub struct IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest, base: TestWithIsolate);

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    pub unsafe fn test_body(&self) {
        let mut dummy_key: i32 = 0;
        rt::scoped!(string, last_value = string::new());
        self.isolate().set_crash_key_string_callbacks(Ptr::to(&mut rt::scoped::<function_4<*const i8, i32, *mut rt::c_void>>(rt::function!({
            let dummy_key = dummy_key.p();
            move |key: Ptr<i8>, size: CrashKeySize| -> Ptr<rt::c_void> {
                expect_streq!(c"v8-deprecated-key".p(), key, c"\"v8-deprecated-key\"", c"key", c"../../test/unittests/api/isolate-unittest.cc", 374);
                expect_eq!(Ptr::to(&mut CrashKeySize::Size32), size.p(), CrashKeySize, CrashKeySize, c"CrashKeySize::Size32", c"size", c"../../test/unittests/api/isolate-unittest.cc", 375);
                dummy_key.cast()
            }
        })).0), Ptr::to(&mut rt::scoped::<function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>>(rt::function!({
            let dummy_key = dummy_key.p();
            let last_value = last_value.p();
            move |key: Ptr<rt::c_void>, value: *mut string_view| {
                let value = *value;
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"&dummy_key".p(), c"key".p(), Ptr::to(&mut { dummy_key }), key.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/api/isolate-unittest.cc".p(), 379, gtest_ar.failure_message()));
                        t_2.assign(t);
                    }
                }
                last_value.assign_move(Ptr::to(&mut rt::scoped(string::with_string_view(value, rt::zeroed!(allocator<i8>))).0));
            }
        })).0));
        expect_false!(
            V8::has_crash_key_callbacks(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i::V8::HasCrashKeyCallbacks()",
            384
        );
        expect_true!(
            self.i_isolate().has_crash_key_string_callbacks(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate()->HasCrashKeyStringCallbacks()",
            385
        );
        self.i_isolate().add_crash_key_string(
            c"v8-deprecated-key".p(),
            CrashKeySize::Size32,
            string_view::of(c"from-isolate"),
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"from-isolate\"".p(), c"last_value".p(), Ptr::new(rt::literal(b"from-isolate\0")), last_value.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".p(),
                        388,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(crash_key_store = CrashKeyStore::construct());
            expect_true!(
                V8::has_crash_key_callbacks(),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"i::V8::HasCrashKeyCallbacks()",
                392
            );
            expect_true!(
                self.i_isolate().has_crash_key_string_callbacks(),
                c"../../test/unittests/api/isolate-unittest.cc",
                c"i_isolate()->HasCrashKeyStringCallbacks()",
                393
            );
            self.i_isolate().add_crash_key_string(
                c"v8-deprecated-key".p(),
                CrashKeySize::Size32,
                string_view::of(c"from-process-wide"),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"v8-deprecated-key".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    crash_key_store.value_for_key(t_2.p(), t.live());
                    EqHelper::compare::<[i8; 18], string, ()>(
                        gtest_ar.p(),
                        c"\"from-process-wide\"".p(),
                        c"crash_key_store.ValueForKey(\"v8-deprecated-key\")".p(),
                        Ptr::new(rt::literal(b"from-process-wide\0")),
                        t_2.live(),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".p(),
                            397,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"from-isolate\"".p(), c"last_value".p(), Ptr::new(rt::literal(b"from-isolate\0")), last_value.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".p(),
                        398,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.isolate().set_crash_key_string_callbacks(
            Ptr::to(&mut rt::scoped(function_4::<*const i8, i32, *mut rt::c_void>::from_ptrrtcvoid(Ptr::null())).0),
            Ptr::to(
                &mut rt::scoped(
                    function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::from_ptrrtcvoid(
                        Ptr::null(),
                    ),
                )
                .0,
            ),
        );
        expect_false_2!(
            self.i_isolate().has_crash_key_string_callbacks(),
            c"../../test/unittests/api/isolate-unittest.cc",
            c"i_isolate()->HasCrashKeyStringCallbacks()",
            404
        );
    }
}

pub static ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_deprecated_isolate_crash_key_string_callbacks_test_test_info() {
    *ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeprecatedIsolateCrashKeyStringCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 367)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 367), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 367), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest>(TestFactoryImpl::<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest>::new_isolate_test_deprecated_isolate_crash_key_string_callbacks_test())).0).release().cast())
    };
}

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest),
    pub delete: unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest),
    pub set_up: unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest),
    pub tear_down: unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest),
    pub test_body: unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest),
    pub setup:
        unsafe fn(*mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestVtable {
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
pub struct IsolateTestIntentionalOomArrayFillCrashKeyTest {
    pub base: TestWithIsolate,
}

rt::derives!(IsolateTestIntentionalOomArrayFillCrashKeyTest, base: TestWithIsolate);

impl IsolateTestIntentionalOomArrayFillCrashKeyTest {
    pub unsafe fn test_body(&self) {
        v8_initialization::V8::set_crash_key_callbacks(
            IsolateTestIntentionalOomArrayFillCrashKeyTestTestBodyClosure { _empty: 0 }.to_fn(),
            Some(move |key: *mut rt::c_void, value: string_view| {
                let key = Ptr::new(key);
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<i32>(c"&dummy_key".p(), c"key".p(), Ptr::to(&mut DUMMY_KEY.p()), key.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".p(),
                                419,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string_view, ()>(c"\"true\"".p(), c"value".p(), Ptr::new(rt::literal(b"true\0")), value.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".p(),
                                420,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                *SET_COUNT.p().m() = (*SET_COUNT.p()).wrapping_add(1);
            }),
        );
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source_str = c"const a = new Array(2 ** 32 - 1);\nObject.defineProperty(a, 0, { writable: false });\nfor (let i = 0; i < 2; ++i) {\n  try {\n    a.fill(0);\n  } catch (e) {\n    if (!(e instanceof TypeError)) throw e;\n  }\n}\n".p();
        let source = Ptr::to(&mut String::new_from_utf8(self.isolate(), source_str, NewStringType::Normal, -1))
            .to_local_checked();
        let script = Ptr::to(&mut Script::compile(context, source, Ptr::null())).to_local_checked();
        Ptr::to(&mut script.run(context)).to_local_checked();
        expect_eq!(
            Ptr::to(&mut 1),
            ALLOC_COUNT.p(),
            i32,
            i32,
            c"1",
            c"alloc_count",
            c"../../test/unittests/api/isolate-unittest.cc",
            443
        );
        expect_eq!(
            Ptr::to(&mut 2),
            SET_COUNT.p(),
            i32,
            i32,
            c"2",
            c"set_count",
            c"../../test/unittests/api/isolate-unittest.cc",
            444
        );
        v8_initialization::V8::set_crash_key_callbacks(None, None);
    }
}

pub static ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_intentional_oom_array_fill_crash_key_test_test_info() {
    *ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IsolateTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntentionalOomArrayFillCrashKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/isolate-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 407)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 407), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".p(), 407), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIsolateTestIntentionalOomArrayFillCrashKeyTest>(TestFactoryImpl::<IsolateTestIntentionalOomArrayFillCrashKeyTest>::new_isolate_test_intentional_oom_array_fill_crash_key_test())).0).release().cast())
    };
}

pub static ALLOC_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static SET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static DUMMY_KEY: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestIntentionalOomArrayFillCrashKeyTestTestBodyClosure {
    pub _empty: u8,
}

impl IsolateTestIntentionalOomArrayFillCrashKeyTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> { rt::zeroed!(Self).call(key, size) }

    pub unsafe fn __invoke_plain(p0: *const i8, p1: i32) -> *mut rt::c_void {
        Self::__invoke(Ptr::new(p0), CrashKeySize::from_raw(p1)).raw()
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const i8, i32) -> *mut rt::c_void> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        if strcmp(key.raw(), c"v8-oom-looks-intentional".as_ptr()) != 0 {
            return Ptr::null();
        }
        expect_eq!(
            Ptr::to(&mut CrashKeySize::Size32),
            size.p(),
            CrashKeySize,
            CrashKeySize,
            c"CrashKeySize::Size32",
            c"size",
            c"../../test/unittests/api/isolate-unittest.cc",
            414
        );
        *ALLOC_COUNT.p().m() = (*ALLOC_COUNT.p()).wrapping_add(1);
        DUMMY_KEY.p().cast()
    }
}

impl IsolateTestIntentionalOomArrayFillCrashKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestIntentionalOomArrayFillCrashKeyTestVtable {
    pub destroy: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest),
    pub delete: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest),
    pub set_up: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest),
    pub tear_down: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest),
    pub test_body: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest),
    pub setup: unsafe fn(*mut IsolateTestIntentionalOomArrayFillCrashKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<IsolateTestIntentionalOomArrayFillCrashKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateTestIntentionalOomArrayFillCrashKeyTestVtable {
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
