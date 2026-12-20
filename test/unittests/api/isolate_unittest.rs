// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/isolate-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_initialization;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{CrashKeyId, CrashKeySize};
use crate::include::v8_context::{BackupIncumbentScope, Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, MemoryPressureLevel};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_platform::{Platform, Task, TaskPriority};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::algorithm::CallWithContext;
use crate::lib::functional::{__policy_storage, function_4, function_5};
use crate::lib::map::MultimapString;
use crate::lib::memory::{
    Delete, UniquePtrIncumbentContextTestBasicTest, UniquePtrIsolateTestCrashKeyCallbacksWorkerThreadTest,
    UniquePtrIsolateTestDebugTraceMaxLengthTest, UniquePtrIsolateTestDebugTraceMinimalTest,
    UniquePtrIsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest,
    UniquePtrIsolateTestIntentionalOomArrayFillCrashKeyTest,
    UniquePtrIsolateTestMemoryPressureNotificationBackgroundTest,
    UniquePtrIsolateTestMemoryPressureNotificationForegroundTest, UniquePtrIsolateTestSetAddCrashKeyCallbackTest,
    UniquePtrTestWithPlatformIsolateCrashKeysTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::baseline::baseline_compiler;
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::Call;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::scavenger::ScopedFullHeapCrashKey;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_151_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_isolate_scope_mixin, get_type_id_test_with_platform_with_default_platform_mixin,
};
use crate::test_::unittests::test_utils::{CountersMode, CrashKeyStore, IsolateWrapper, TestWithIsolate, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    cmp_helper_streq, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureTask {
    pub base: Task,
    pub isolate: *mut Isolate,
    pub semaphore: *mut Semaphore,
}

impl MemoryPressureTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, semaphore: *mut Semaphore) -> Self {
        let mut this = Self { base: Task::new(), isolate, semaphore };
        this.base.vptr = rt::table!(MEMORY_PRESSURE_TASK_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryPressureTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Task::destroy(this as *mut Task); }

    /// v8::Task implementation.
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Isolate::memory_pressure_notification((*this).isolate, MemoryPressureLevel::Critical);
        Semaphore::signal((*this).semaphore);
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
        type_info: std::ptr::null(),
        slots: MemoryPressureTaskVtable {
            destroy: MemoryPressureTask::destroy,
            delete: |p0| unsafe {
                MemoryPressureTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: MemoryPressureTask::run,
        },
    },));

rt::forward!(MemoryPressureTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Check that triggering a memory pressure notification on the isolate thread
/// doesn't request a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationForegroundTest {
    pub base: TestWithIsolate,
}

impl IsolateTestMemoryPressureNotificationForegroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackGuard::check_gc(isolate::Isolate::stack_guard(
                        i_isolate
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        57,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        Isolate::memory_pressure_notification(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            MemoryPressureLevel::Critical,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackGuard::check_gc(isolate::Isolate::stack_guard(
                        i_isolate
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        59,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemoryPressureNotificationForeground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                53,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                53,
            ),
            UniquePtrIsolateTestMemoryPressureNotificationForegroundTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IsolateTestMemoryPressureNotificationForegroundTest>,
                    UniquePtrIsolateTestMemoryPressureNotificationForegroundTest,
                >(TestFactoryImpl::<
                    IsolateTestMemoryPressureNotificationForegroundTest,
                >::new_isolate_test_memory_pressure_notification_foreground_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTestMemoryPressureNotificationForegroundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_FOREGROUND_TEST_VTABLE);
        // Check that triggering a memory pressure notification on the isolate thread
        // doesn't request a GC interrupt.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestMemoryPressureNotificationForegroundTestVtable {
        destroy: IsolateTestMemoryPressureNotificationForegroundTest::destroy,
        delete: |p0| unsafe {
            IsolateTestMemoryPressureNotificationForegroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestMemoryPressureNotificationForegroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Check that triggering a memory pressure notification on an background thread
/// requests a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestMemoryPressureNotificationBackgroundTest {
    pub base: TestWithIsolate,
}

impl IsolateTestMemoryPressureNotificationBackgroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let i_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut isolate::Isolate;
        rt::object!(semaphore = Semaphore::construct(0));
        Platform::post_task_on_worker_thread(
            V8::get_current_platform(),
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<MemoryPressureTask, default_delete<MemoryPressureTask>>,
                MemoryPressureTask,
            >(
                &mut rt::scoped(make_unique::<
                    MemoryPressureTask,
                    unique_ptr<MemoryPressureTask, default_delete<MemoryPressureTask>>,
                >(MemoryPressureTask::new(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    semaphore,
                )))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
        );
        Semaphore::wait(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackGuard::check_gc(isolate::Isolate::stack_guard(
                        i_isolate
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        76,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        pump_message_loop(
            V8::get_current_platform(),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            MessageLoopBehavior::DoNotWait,
        );
    }
}

pub static ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_memory_pressure_notification_background_test_test_info() {
    *ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemoryPressureNotificationBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                64,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrIsolateTestMemoryPressureNotificationBackgroundTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IsolateTestMemoryPressureNotificationBackgroundTest>,
                    UniquePtrIsolateTestMemoryPressureNotificationBackgroundTest,
                >(TestFactoryImpl::<
                    IsolateTestMemoryPressureNotificationBackgroundTest,
                >::new_isolate_test_memory_pressure_notification_background_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTestMemoryPressureNotificationBackgroundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_MEMORY_PRESSURE_NOTIFICATION_BACKGROUND_TEST_VTABLE);
        // Check that triggering a memory pressure notification on an background thread
        // requests a GC interrupt.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestMemoryPressureNotificationBackgroundTestVtable {
        destroy: IsolateTestMemoryPressureNotificationBackgroundTest::destroy,
        delete: |p0| unsafe {
            IsolateTestMemoryPressureNotificationBackgroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestMemoryPressureNotificationBackgroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Check that Isolate::get_incumbent_context() returns the correct one in basic
/// scenarios.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTestBasicTest {
    pub base: TestWithIsolate,
}

impl IncumbentContextTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let str_ = move |s: *const i8| {
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                s,
                NewStringType::Normal,
                -1,
            ))
        };
        let run = move |context: Local<Context>, script: *const i8| -> Local<Value> {
            rt::object!(scope = ContextScope::construct(context));
            MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    context,
                    str_(script),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                context,
            ))
        };
        // Set up the test environment; three contexts with getIncumbentGlobal()
        // function.
        let get_incumbent_global = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let incumbent_context =
                    Isolate::get_incumbent_context(FunctionCallbackInfo::<Value>::get_isolate(info));
                ReturnValue::<Value>::set_local::<Object>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    Context::global(Local::<Context>::arrow(&raw const incumbent_context)),
                );
            }),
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
        let global_template = ObjectTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            c"getIncumbentGlobal".as_ptr(),
            Local::<Data>::from_local_function_template(get_incumbent_global),
            NONE,
        );
        let context_a = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context_b = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context_c = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let global_a = Context::global(Local::<Context>::arrow(&raw const context_a));
        let global_b = Context::global(Local::<Context>::arrow(&raw const context_b));
        let global_c = Context::global(Local::<Context>::arrow(&raw const context_c));
        let security_token: Local<String> = str_(c"security_token".as_ptr());
        Context::set_security_token(
            Local::<Context>::arrow(&raw const context_a),
            Local::<Value>::from_local(security_token),
        );
        Context::set_security_token(
            Local::<Context>::arrow(&raw const context_b),
            Local::<Value>::from_local(security_token),
        );
        Context::set_security_token(
            Local::<Context>::arrow(&raw const context_c),
            Local::<Value>::from_local(security_token),
        );
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const global_a),
            context_a,
            Local::<Value>::from_local(str_(c"b".as_ptr())),
            Local::<Value>::from_local_object(global_b),
        ));
        Maybe::<bool>::to_checked(&Object::set(
            Local::<Object>::arrow(&raw const global_b),
            context_b,
            Local::<Value>::from_local(str_(c"c".as_ptr())),
            Local::<Value>::from_local_object(global_c),
        ));
        // Test scenario 2: A -> B -> C, then the incumbent is C.
        run(context_a, c"funcA = function() { return b.funcB(); }".as_ptr());
        run(context_b, c"funcB = function() { return c.getIncumbentGlobal(); }".as_ptr());
        // Without BackupIncumbentScope.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Object>, Local<Value>>(
                &raw mut gtest_ar,
                c"global_b".as_ptr(),
                c"Run(context_a, \"funcA()\")".as_ptr(),
                &raw const global_b,
                &run(context_a, c"funcA()".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            // With BackupIncumbentScope.
            rt::object!(backup_incumbent = BackupIncumbentScope::construct(context_a));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Object>, Local<Value>>(
                    &raw mut gtest_ar,
                    c"global_b".as_ptr(),
                    c"Run(context_a, \"funcA()\")".as_ptr(),
                    &raw const global_b,
                    &run(context_a, c"funcA()".as_ptr()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Test scenario 2: A -> B -> C -> C, then the incumbent is C.
        run(context_a, c"funcA = function() { return b.funcB(); }".as_ptr());
        run(context_b, c"funcB = function() { return c.funcC(); }".as_ptr());
        run(context_c, c"funcC = function() { return getIncumbentGlobal(); }".as_ptr());
        // Without BackupIncumbentScope.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Local<Object>, Local<Value>>(
                &raw mut gtest_ar,
                c"global_c".as_ptr(),
                c"Run(context_a, \"funcA()\")".as_ptr(),
                &raw const global_c,
                &run(context_a, c"funcA()".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            // With BackupIncumbentScope.
            rt::object!(backup_incumbent = BackupIncumbentScope::construct(context_a));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Local<Object>, Local<Value>>(
                    &raw mut gtest_ar,
                    c"global_c".as_ptr(),
                    c"Run(context_a, \"funcA()\")".as_ptr(),
                    &raw const global_c,
                    &run(context_a, c"funcA()".as_ptr()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static INCUMBENT_CONTEXT_TEST_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_incumbent_context_test_basic_test_test_info() {
    *INCUMBENT_CONTEXT_TEST_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IncumbentContextTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                84,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrIncumbentContextTestBasicTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IncumbentContextTestBasicTest>,
                    UniquePtrIncumbentContextTestBasicTest,
                >(
                    TestFactoryImpl::<IncumbentContextTestBasicTest>::new_incumbent_context_test_basic_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl IncumbentContextTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(INCUMBENT_CONTEXT_TEST_BASIC_TEST_VTABLE);
        // Check that Isolate::get_incumbent_context() returns the correct one in basic
        // scenarios.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
        type_info: std::ptr::null(),
        slots: IncumbentContextTestBasicTestVtable {
            destroy: IncumbentContextTestBasicTest::destroy,
            delete: |p0| unsafe {
                IncumbentContextTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IncumbentContextTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::thread_local! { pub static CRASH_KEYS: MultimapString => |this: *mut MultimapString| unsafe {
    MultimapString::construct(this);
    rt::at_thread_exit!(this);
}; }

pub unsafe fn crash_key_callback(id: CrashKeyId, value: *const string) {
    MultimapString::insert_crash_key_id(
        CRASH_KEYS.p(),
        &mut rt::scoped(pair::<CrashKeyId, string>::with_u1_4::<*const string, (), false, (), ()>(id, value)).0,
    );
}

pub unsafe fn crash_key_callback_plain(p0: i32, p1: *const string) { crash_key_callback(CrashKeyId::from_raw(p0), p1) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestSetAddCrashKeyCallbackTest {
    pub base: TestWithIsolate,
}

impl IsolateTestSetAddCrashKeyCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MultimapString::clear(CRASH_KEYS.p());
        Isolate::set_add_crash_key_callback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(crash_key_callback_plain),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MultimapString::empty(CRASH_KEYS.p())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        157,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_keys.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_set_add_crash_key_callback_test_test_info() {
    *ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetAddCrashKeyCallback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 152)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 152), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 152), UniquePtrIsolateTestSetAddCrashKeyCallbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IsolateTestSetAddCrashKeyCallbackTest>, UniquePtrIsolateTestSetAddCrashKeyCallbackTest>(TestFactoryImpl::<IsolateTestSetAddCrashKeyCallbackTest>::new_isolate_test_set_add_crash_key_callback_test())).0) as *mut TestFactoryBase)
    };
}

impl IsolateTestSetAddCrashKeyCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_SET_ADD_CRASH_KEY_CALLBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestSetAddCrashKeyCallbackTestVtable {
        destroy: IsolateTestSetAddCrashKeyCallbackTest::destroy,
        delete: |p0| unsafe {
            IsolateTestSetAddCrashKeyCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestSetAddCrashKeyCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformIsolateCrashKeysTest {
    pub base: TestWithPlatform,
}

impl TestWithPlatformIsolateCrashKeysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        rt::object!(isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, true));
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = isolate::Isolate::heap_mut(i_isolate);
        let mut expected_keys_count: usize = 3;
        let mut main_isolate_address = rt::room!(string);
        CrashKeyStore::value_for_key(
            &raw mut main_isolate_address,
            crash_key_store,
            &rt::scoped(string::with_s(c"v8_isolate_address".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let _main_isolate_address = rt::guard(&raw mut main_isolate_address);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(string::starts_with_str(
                        &raw const main_isolate_address,
                        c"0x".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        169,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"main_isolate_address.starts_with(\"0x\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                        *t.p() = string::with_s(c"v8_ro_space_firstpage_address".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(string::starts_with_str(
                            t_2.live(),
                            c"0x".as_ptr(),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.ValueForKey(\"v8_ro_space_firstpage_address\") .starts_with(\"0x\")"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                        *t.p() = string::with_s(c"v8_old_space_firstpage_address".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(string::starts_with_str(
                            t_2.live(),
                            c"0x".as_ptr(),
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        173,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.ValueForKey(\"v8_old_space_firstpage_address\") .starts_with(\"0x\")"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        if isolate::Isolate::snapshot_available(i_isolate) {
            expected_keys_count = expected_keys_count.wrapping_add(2);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                            crash_key_store,
                            &rt::scoped(string::with_s(
                                c"v8_snapshot_checksum_calculated".as_ptr(),
                                rt::zeroed!(allocator<i8>)
                            ))
                            .0
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            176,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8_snapshot_checksum_calculated\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                            crash_key_store,
                            &rt::scoped(string::with_s(
                                c"v8_snapshot_checksum_expected".as_ptr(),
                                rt::zeroed!(allocator<i8>)
                            ))
                            .0
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            177,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8_snapshot_checksum_expected\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        if Heap::code_range_base(heap) != 0 {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                            *t.p() = string::with_s(c"v8_code_range_base_address".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(string::starts_with_str(
                                t_2.live(),
                                c"0x".as_ptr(),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            183,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.ValueForKey(\"v8_code_range_base_address\") .starts_with(\"0x\")"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        if !PagedSpaceBase::first_page_mut(Heap::code_space(heap) as *mut PagedSpaceBase).is_null() {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                            *t.p() =
                                string::with_s(c"v8_code_space_firstpage_address".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(string::starts_with_str(
                                t_2.live(),
                                c"0x".as_ptr(),
                            )),
                            expected_result: true,
                        }
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            188,
                            string::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"crash_key_store.ValueForKey(\"v8_code_space_firstpage_address\") .starts_with(\"0x\")".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_keys_count".as_ptr(),
                c"crash_key_store.size()".as_ptr(),
                &raw const expected_keys_count,
                &CrashKeyStore::size(crash_key_store),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // A secondary Isolate must not overwrite the main Isolate's crash keys, and
        // concurrent Scavenge scopes only clear "dump-type" when the last scope
        // exits.
        {
            rt::object!(worker_isolate_wrapper = IsolateWrapper::construct(CountersMode::NoCounters, false));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                        &raw mut gtest_ar,
                        c"main_isolate_address".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8_isolate_address\")".as_ptr(),
                        &raw const main_isolate_address,
                        {
                            CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                *t.p() = string::with_s(c"v8_isolate_address".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::object!(main_scavenge = ScopedFullHeapCrashKey::construct());
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        EqHelper::compare::<[i8; 5], string>(
                            &raw mut gtest_ar,
                            c"\"heap\"".as_ptr(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                            rt::literal(b"heap\0"),
                            {
                                CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                    *t.p() = string::with_s(c"dump-type".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                });
                                t_2.live()
                            },
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                202,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    rt::object!(worker_scavenge = ScopedFullHeapCrashKey::construct());
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            EqHelper::compare::<[i8; 5], string>(
                                &raw mut gtest_ar,
                                c"\"heap\"".as_ptr(),
                                c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                                rt::literal(b"heap\0"),
                                {
                                    CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                        *t.p() = string::with_s(c"dump-type".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    });
                                    t_2.live()
                                },
                            );
                        }
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                    205,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        EqHelper::compare::<[i8; 5], string>(
                            &raw mut gtest_ar,
                            c"\"heap\"".as_ptr(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                            rt::literal(b"heap\0"),
                            {
                                CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                    *t.p() = string::with_s(c"dump-type".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                });
                                t_2.live()
                            },
                        );
                    }
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                207,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    EqHelper::compare::<[i8; 1], string>(
                        &raw mut gtest_ar,
                        c"\"\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                        {
                            CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                *t.p() = string::with_s(c"dump-type".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Deprecated per-Isolate callback is ignored (no-op).
        MultimapString::clear(CRASH_KEYS.p());
        Isolate::set_add_crash_key_callback(IsolateWrapper::isolate(isolate_wrapper), Some(crash_key_callback_plain));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MultimapString::empty(CRASH_KEYS.p())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        217,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_keys.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_with_platform_isolate_crash_keys_test_test_info() {
    *TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TestWithPlatform".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IsolateCrashKeys".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 160)).0, get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 160), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 160), UniquePtrTestWithPlatformIsolateCrashKeysTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TestWithPlatformIsolateCrashKeysTest>, UniquePtrTestWithPlatformIsolateCrashKeysTest>(TestFactoryImpl::<TestWithPlatformIsolateCrashKeysTest>::new_test_with_platform_isolate_crash_keys_test())).0) as *mut TestFactoryBase)
    };
}

impl TestWithPlatformIsolateCrashKeysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(TEST_WITH_PLATFORM_ISOLATE_CRASH_KEYS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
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
    type_info: std::ptr::null(),
    slots: TestWithPlatformIsolateCrashKeysTestVtable {
        destroy: TestWithPlatformIsolateCrashKeysTest::destroy,
        delete: |p0| unsafe {
            TestWithPlatformIsolateCrashKeysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TestWithPlatformIsolateCrashKeysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDebugTraceMinimalTest {
    pub base: TestWithIsolate,
}

impl IsolateTestDebugTraceMinimalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let print_stack = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let i_isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
                isolate::Isolate::report_stack_as_crash_key(i_isolate);
            }),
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
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"printStack".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
                &mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const print_stack), context),
            )),
        )
        .check();
        let script_src: *const i8 = c"function f3() { return printStack(); }\nfunction f2() { return f3(); }\nfunction f1() { return f2(); }\nf1();".as_ptr();
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            script_src,
            NewStringType::Normal,
            -1,
        ));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    c"test.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(context, source, origin));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                        crash_key_store,
                        &rt::scoped(string::with_s(c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        252,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut output = rt::room!(string);
        CrashKeyStore::value_for_key(
            &raw mut output,
            crash_key_store,
            &rt::scoped(string::with_s(c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let _output = rt::guard(&raw mut output);
        let expected_output: *const i8 = c"f3 in test.js\nf2 in =\nf1 in =\n<none> in =\n$\n".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, *const i8>(
                &raw mut gtest_ar,
                c"output".as_ptr(),
                c"expected_output".as_ptr(),
                &raw const output,
                &raw const expected_output,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_debug_trace_minimal_test_test_info() {
    *ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DebugTraceMinimal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                220,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                220,
            ),
            UniquePtrIsolateTestDebugTraceMinimalTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IsolateTestDebugTraceMinimalTest>,
                    UniquePtrIsolateTestDebugTraceMinimalTest,
                >(
                    TestFactoryImpl::<IsolateTestDebugTraceMinimalTest>::new_isolate_test_debug_trace_minimal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTestDebugTraceMinimalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_DEBUG_TRACE_MINIMAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestDebugTraceMinimalTestVtable {
        destroy: IsolateTestDebugTraceMinimalTest::destroy,
        delete: |p0| unsafe {
            IsolateTestDebugTraceMinimalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestDebugTraceMinimalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDebugTraceMaxLengthTest {
    pub base: TestWithIsolate,
}

impl IsolateTestDebugTraceMaxLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(crash_key_store = CrashKeyStore::construct());
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let print_stack = FunctionTemplate::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let i_isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
                isolate::Isolate::report_stack_as_crash_key(i_isolate);
            }),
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
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"printStack".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
                &mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const print_stack), context),
            )),
        )
        .check();
        // Build a deep stack with long function names to exceed the 1024-byte cap.
        rt::scoped!(
            string,
            script_src =
                string::with_s(c"function leaf() { return printStack(); }\n".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let frame_count: i32 = 40;
        rt::scoped!(string, callee = string::with_s(c"leaf".as_ptr(), rt::zeroed!(allocator<i8>)));
        for i in 0..frame_count {
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_str(t_2.p(), c"fn_".as_ptr(), {
                    to_string(t.p(), i);
                    t.live()
                });
                add(&raw mut name, t_2.live(), {
                    *t_3.p() = string::with_n(60, b'a' as i8, rt::zeroed!(allocator<i8>));
                    t_3.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                add_str_string(
                    t_4.p(),
                    {
                        add_copy(
                            t_3.p(),
                            {
                                add_str_string(
                                    t_2.p(),
                                    {
                                        add_str_copy(t.p(), c"function ".as_ptr(), &raw const name);
                                        t.live()
                                    },
                                    c"() { return ".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const callee,
                        );
                        t_3.live()
                    },
                    c"(); }\n".as_ptr(),
                );
                string::add_assign(&raw mut script_src, t_4.live());
            }
            string::assign_str_str_2(&raw mut callee, &raw const name);
        }
        {
            rt::temp!(t, string);
            add_copy_copy_str(t.p(), &raw const callee, c"();".as_ptr());
            string::add_assign(&raw mut script_src, t.live());
        }
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            string::c_str(&raw const script_src),
            NewStringType::Normal,
            -1,
        ));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    c"test.js".as_ptr(),
                    NewStringType::Normal,
                    -1
                ))),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(context, source, origin));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                        crash_key_store,
                        &rt::scoped(string::with_s(c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        300,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        let mut output = rt::room!(string);
        CrashKeyStore::value_for_key(
            &raw mut output,
            crash_key_store,
            &rt::scoped(string::with_s(c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let _output = rt::guard(&raw mut output);
        // The reported stack trace is only cut off between frames but not in the
        // middle, so we should exceed the 1024 bytes. However, limit this to at most
        // 100 bytes (60 bytes function name + some space for file name/etc.).
        // The full stack trace has over 3000 characters.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"kMaxLength".as_ptr(),
                c"output.size()".as_ptr(),
                MAX_LENGTH_STATIC.p(),
                &string::size(&raw const output),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"output.size()".as_ptr(),
                c"kMaxLength + 100u".as_ptr(),
                &string::size(&raw const output),
                &(1024 + 100),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_debug_trace_max_length_test_test_info() {
    *ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DebugTraceMaxLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                263,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                263,
            ),
            UniquePtrIsolateTestDebugTraceMaxLengthTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IsolateTestDebugTraceMaxLengthTest>,
                    UniquePtrIsolateTestDebugTraceMaxLengthTest,
                >(
                    TestFactoryImpl::<IsolateTestDebugTraceMaxLengthTest>::new_isolate_test_debug_trace_max_length_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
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
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_DEBUG_TRACE_MAX_LENGTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestDebugTraceMaxLengthTestVtable {
        destroy: IsolateTestDebugTraceMaxLengthTest::destroy,
        delete: |p0| unsafe {
            IsolateTestDebugTraceMaxLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestDebugTraceMaxLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCrashKeyThread {
    pub base: Thread,
}

impl WorkerCrashKeyThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"WorkerCrashKeyThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(WORKER_CRASH_KEY_THREAD_VTABLE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let context = Context::make(
                worker_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let i_worker_isolate = worker_isolate as *mut isolate::Isolate;
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(V8::has_crash_key_callbacks()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            331,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"internal::V8::HasCrashKeyCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(isolate::Isolate::has_crash_key_string_callbacks(
                            i_worker_isolate
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            332,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_worker_isolate->HasCrashKeyStringCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let key = isolate::Isolate::allocate_crash_key_string(
                i_worker_isolate,
                c"v8-worker-crash-key".as_ptr(),
                CrashKeySize::Size64,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_mutrtcvoid::<rt::c_void>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            335,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            isolate::Isolate::set_crash_key_string(i_worker_isolate, key, string_view::of(c"first-value"));
            isolate::Isolate::set_crash_key_string(i_worker_isolate, key, string_view::of(c"updated-from-worker"));
            V8::add_crash_key(c"v8-direct-crash-key".as_ptr(), CrashKeySize::Size32, string_view::of(c"direct-value"));
        }
        Isolate::dispose(worker_isolate);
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
    unsafe fn destroy(this: *mut WorkerCrashKeyThread) { WorkerCrashKeyThread::destroy(this) }
}

pub static WORKER_CRASH_KEY_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerCrashKeyThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkerCrashKeyThreadVtable {
            destroy: WorkerCrashKeyThread::destroy,
            delete: |p0| unsafe {
                WorkerCrashKeyThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: WorkerCrashKeyThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestCrashKeyCallbacksWorkerThreadTest {
    pub base: TestWithIsolate,
}

impl IsolateTestCrashKeyCallbacksWorkerThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(crash_key_store = CrashKeyStore::construct());
            rt::object!(worker_thread = WorkerCrashKeyThread::construct());
            LocalHeap::execute_main_thread_while_parked::<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>(
                isolate::Isolate::main_thread_local_heap(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure { worker_thread },
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                            crash_key_store,
                            &rt::scoped(string::with_s(c"v8-worker-crash-key".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            356,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8-worker-crash-key\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    EqHelper::compare::<[i8; 20], string>(
                        &raw mut gtest_ar,
                        c"\"updated-from-worker\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-worker-crash-key\")".as_ptr(),
                        rt::literal(b"updated-from-worker\0"),
                        {
                            CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                *t.p() = string::with_s(c"v8-worker-crash-key".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(CrashKeyStore::has_key(
                            crash_key_store,
                            &rt::scoped(string::with_s(c"v8-direct-crash-key".as_ptr(), rt::zeroed!(allocator<i8>))).0
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            359,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8-direct-crash-key\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    EqHelper::compare::<[i8; 13], string>(
                        &raw mut gtest_ar,
                        c"\"direct-value\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-direct-crash-key\")".as_ptr(),
                        rt::literal(b"direct-value\0"),
                        {
                            CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                *t.p() = string::with_s(c"v8-direct-crash-key".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            361,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(V8::has_crash_key_callbacks()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        363,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isolate::Isolate::has_crash_key_string_callbacks(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        364,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_isolate_test_crash_key_callbacks_worker_thread_test_test_info() {
    *ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CrashKeyCallbacksWorkerThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 347)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 347), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 347), UniquePtrIsolateTestCrashKeyCallbacksWorkerThreadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IsolateTestCrashKeyCallbacksWorkerThreadTest>, UniquePtrIsolateTestCrashKeyCallbacksWorkerThreadTest>(TestFactoryImpl::<IsolateTestCrashKeyCallbacksWorkerThreadTest>::new_isolate_test_crash_key_callbacks_worker_thread_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure {
    pub worker_thread: *mut WorkerCrashKeyThread,
}

impl IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        check!(Thread::start((*this).worker_thread as *mut Thread), c"worker_thread.Start()");
        Thread::join((*this).worker_thread as *mut Thread);
    }
}

impl IsolateTestCrashKeyCallbacksWorkerThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_CRASH_KEY_CALLBACKS_WORKER_THREAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestCrashKeyCallbacksWorkerThreadTestVtable {
        destroy: IsolateTestCrashKeyCallbacksWorkerThreadTest::destroy,
        delete: |p0| unsafe {
            IsolateTestCrashKeyCallbacksWorkerThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestCrashKeyCallbacksWorkerThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure as Call: call(this: *const Self) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    pub base: TestWithIsolate,
}

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut dummy_key: i32 = 0;
        rt::scoped!(string, last_value = string::new());
        {
            rt::temp!(t, function_4<*const i8, i32, *mut rt::c_void>);
            rt::temp!(t_2, function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>);
            Isolate::set_crash_key_string_callbacks(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                {
                    function_4::<*const i8, i32, *mut rt::c_void>::construct::<
                        IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
                    >(
                        t.p(),
                        IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure {
                            dummy_key: &raw mut dummy_key,
                        },
                    );
                    t.live()
                },
                {
                    function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::construct::<
                        IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2,
                    >(
                        t_2.p(),
                        IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2 {
                            dummy_key: &raw mut dummy_key,
                            last_value: &raw mut last_value,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(V8::has_crash_key_callbacks()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        384,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isolate::Isolate::has_crash_key_string_callbacks(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        385,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        isolate::Isolate::add_crash_key_string(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            c"v8-deprecated-key".as_ptr(),
            CrashKeySize::Size32,
            string_view::of(c"from-isolate"),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], string>(
                &raw mut gtest_ar,
                c"\"from-isolate\"".as_ptr(),
                c"last_value".as_ptr(),
                rt::literal(b"from-isolate\0"),
                &raw const last_value,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(crash_key_store = CrashKeyStore::construct());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(V8::has_crash_key_callbacks()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            392,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(isolate::Isolate::has_crash_key_string_callbacks(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                            393,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            isolate::Isolate::add_crash_key_string(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"v8-deprecated-key".as_ptr(),
                CrashKeySize::Size32,
                string_view::of(c"from-process-wide"),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    EqHelper::compare::<[i8; 18], string>(
                        &raw mut gtest_ar,
                        c"\"from-process-wide\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-deprecated-key\")".as_ptr(),
                        rt::literal(b"from-process-wide\0"),
                        {
                            CrashKeyStore::value_for_key(t_2.p(), crash_key_store, {
                                *t.p() = string::with_s(c"v8-deprecated-key".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            397,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 13], string>(
                    &raw mut gtest_ar,
                    c"\"from-isolate\"".as_ptr(),
                    c"last_value".as_ptr(),
                    rt::literal(b"from-isolate\0"),
                    &raw const last_value,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            398,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        Isolate::set_crash_key_string_callbacks(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &mut rt::scoped(function_4::<*const i8, i32, *mut rt::c_void>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()))
            .0,
            &mut rt::scoped(function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isolate::Isolate::has_crash_key_string_callbacks(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/api/isolate-unittest.cc"),
                        404,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_deprecated_isolate_crash_key_string_callbacks_test_test_info() {
    *ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DeprecatedIsolateCrashKeyStringCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                367,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                367,
            ),
            UniquePtrIsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest>,
                    UniquePtrIsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest,
                >(TestFactoryImpl::<
                    IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest,
                >::new_isolate_test_deprecated_isolate_crash_key_string_callbacks_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure {
    pub dummy_key: *mut i32,
}

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"\"v8-deprecated-key\"".as_ptr(),
                c"key".as_ptr(),
                c"v8-deprecated-key".as_ptr(),
                key,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CrashKeySize, CrashKeySize>(
                &raw mut gtest_ar,
                c"CrashKeySize::Size32".as_ptr(),
                c"size".as_ptr(),
                &CrashKeySize::Size32,
                &raw const size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        (*this).dummy_key as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2 {
    pub dummy_key: *mut i32,
    pub last_value: *mut string,
}

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut rt::c_void, value: string_view) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<i32, rt::c_void>(
                &raw mut gtest_ar,
                c"&dummy_key".as_ptr(),
                c"key".as_ptr(),
                &{ (*this).dummy_key },
                &raw const key,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        string::assign_move((*this).last_value, &mut rt::scoped(string::with_t(value, rt::zeroed!(allocator<i8>))).0);
    }
}

impl IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(ISOLATE_TEST_DEPRECATED_ISOLATE_CRASH_KEY_STRING_CALLBACKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestVtable {
        destroy: IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest::destroy,
        delete: |p0| unsafe {
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure as CallWithContext<*const i8, CrashKeySize, *mut rt::c_void>: call(this: *const Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void = Self::call);
rt::forward!(IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure_2 as baseline_compiler::Call<*mut rt::c_void, string_view>: call(this: *const Self, key: *mut rt::c_void, value: string_view) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTestIntentionalOomArrayFillCrashKeyTest {
    pub base: TestWithIsolate,
}

impl IsolateTestIntentionalOomArrayFillCrashKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        v8_initialization::V8::set_crash_key_callbacks(
            Some(move |key: *const i8, size: i32| -> *mut rt::c_void {
                let size = CrashKeySize::from_raw(size);
                if strcmp(key, c"v8-oom-looks-intentional".as_ptr()) != 0 {
                    return std::ptr::null_mut::<rt::c_void>();
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<CrashKeySize, CrashKeySize>(
                        &raw mut gtest_ar,
                        c"CrashKeySize::Size32".as_ptr(),
                        c"size".as_ptr(),
                        &CrashKeySize::Size32,
                        &raw const size,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                414,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                *ALLOC_COUNT.p() = (*ALLOC_COUNT.p()).wrapping_add(1);
                DUMMY_KEY.p() as *mut rt::c_void
            }),
            Some(move |key: *mut rt::c_void, value: string_view| {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_ptr_ptr::<i32, rt::c_void>(
                        &raw mut gtest_ar,
                        c"&dummy_key".as_ptr(),
                        c"key".as_ptr(),
                        &DUMMY_KEY.p(),
                        &raw const key,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                419,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<[i8; 5], string_view>(
                        &raw mut gtest_ar,
                        c"\"true\"".as_ptr(),
                        c"value".as_ptr(),
                        rt::literal(b"true\0"),
                        &raw const value,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                420,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                *SET_COUNT.p() = (*SET_COUNT.p()).wrapping_add(1);
            }),
        );
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source_str: *const i8 = c"const a = new Array(2 ** 32 - 1);\nObject.defineProperty(a, 0, { writable: false });\nfor (let i = 0; i < 2; ++i) {\n  try {\n    a.fill(0);\n  } catch (e) {\n    if (!(e instanceof TypeError)) throw e;\n  }\n}\n".as_ptr();
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            source_str,
            NewStringType::Normal,
            -1,
        ));
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"alloc_count".as_ptr(),
                &1,
                ALLOC_COUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"2".as_ptr(), c"set_count".as_ptr(), &2, SET_COUNT.p());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        v8_initialization::V8::set_crash_key_callbacks(None, None);
    }
}

pub static ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_isolate_test_intentional_oom_array_fill_crash_key_test_test_info() {
    *ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IntentionalOomArrayFillCrashKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 407)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 407), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/isolate-unittest.cc".as_ptr(), 407), UniquePtrIsolateTestIntentionalOomArrayFillCrashKeyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IsolateTestIntentionalOomArrayFillCrashKeyTest>, UniquePtrIsolateTestIntentionalOomArrayFillCrashKeyTest>(TestFactoryImpl::<IsolateTestIntentionalOomArrayFillCrashKeyTest>::new_isolate_test_intentional_oom_array_fill_crash_key_test())).0) as *mut TestFactoryBase)
    };
}

pub static ALLOC_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static SET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub static DUMMY_KEY: rt::Global<i32> = rt::Global::new(0);

impl IsolateTestIntentionalOomArrayFillCrashKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(ISOLATE_TEST_INTENTIONAL_OOM_ARRAY_FILL_CRASH_KEY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: IsolateTestIntentionalOomArrayFillCrashKeyTestVtable {
        destroy: IsolateTestIntentionalOomArrayFillCrashKeyTest::destroy,
        delete: |p0| unsafe {
            IsolateTestIntentionalOomArrayFillCrashKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IsolateTestIntentionalOomArrayFillCrashKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
