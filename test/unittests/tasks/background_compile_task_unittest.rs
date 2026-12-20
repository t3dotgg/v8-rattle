// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/background-compile-task-unittest.cc

use crate::include::v8_platform::{Platform, Task, TaskPriority};
use crate::include::v8_primitive::ExternalOneByteStringResource;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    Delete, UniquePtrBackgroundCompileTaskTestCompileAndRunTest, UniquePtrBackgroundCompileTaskTestCompileFailureTest,
    UniquePtrBackgroundCompileTaskTestCompileOnBackgroundThreadTest, UniquePtrBackgroundCompileTaskTestConstructTest,
    UniquePtrBackgroundCompileTaskTestEagerInnerFunctionsTest,
    UniquePtrBackgroundCompileTaskTestLazyInnerFunctionsTest, UniquePtrBackgroundCompileTaskTestSyntaxErrorTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check_not_null, check_null};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{BackgroundCompileTask, ClearExceptionFlag, Compiler};
use crate::src::common::globals::js_parameter_count;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::init::v8::V8;
use crate::src::logging::counters::Counters;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_125_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_background_compile_task_test;
use crate::test_::unittests::test_helpers::{
    ScriptResource, create_shared_function_info, source_character_stream_for_shared,
};
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true_3,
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest {
    pub base: TestWithNativeContext,
    pub allocator: *mut AccountingAllocator,
}

impl BackgroundCompileTaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_VTABLE);
        (*this).allocator = Isolate::allocator(TestWithNativeContext::isolate(this as *const TestWithNativeContext));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::construct(p);
        *SAVE_FLAGS.p() = p;
    }

    #[inline]
    pub unsafe fn tear_down_test_suite() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            SaveFlags::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        *SAVE_FLAGS.p() = std::ptr::null_mut::<SaveFlags>();
    }

    #[inline]
    pub unsafe fn new_background_compile_task(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
    ) -> *mut BackgroundCompileTask {
        let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
        BackgroundCompileTask::construct(
            p,
            isolate,
            shared,
            source_character_stream_for_shared(isolate, DirectHandle::<SharedFunctionInfo>::from_handle(shared)),
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate)),
            Counters::compile_function_on_background(Isolate::counters(isolate)),
            V8_FLAGS.stack_size.to_i32(),
        );
        p
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_VTABLE: rt::Const<(rt::VTable<BackgroundCompileTaskTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompileTaskTestVtable {
            destroy: BackgroundCompileTaskTest::destroy,
            delete: |p0| unsafe {
                BackgroundCompileTaskTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static SAVE_FLAGS: rt::Global<*mut SaveFlags> = rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestConstructTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestConstructTest {
    pub unsafe fn test_body(this: *mut Self) {
        let shared = create_shared_function_info(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        71,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        let _task = rt::scoped(unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(
            BackgroundCompileTaskTest::new_background_compile_task(
                this as *mut BackgroundCompileTaskTest,
                TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                shared,
            ),
        ));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Construct".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 68)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 68), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 68), UniquePtrBackgroundCompileTaskTestConstructTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestConstructTest>, UniquePtrBackgroundCompileTaskTestConstructTest>(TestFactoryImpl::<BackgroundCompileTaskTestConstructTest>::new_background_compile_task_test_construct_test())).0) as *mut TestFactoryBase)
    };
}

impl BackgroundCompileTaskTestConstructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_CONSTRUCT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestConstructTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestConstructTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestConstructTestVtable {
        destroy: BackgroundCompileTaskTestConstructTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestConstructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestConstructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestSyntaxErrorTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestSyntaxErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(c"^^^".as_ptr(), 3, js_parameter_count(0) as u16),
        );
        let shared =
            create_shared_function_info(TestWithNativeContext::isolate(this as *const TestWithNativeContext), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        BackgroundCompileTask::run_on_main_thread(
            task.arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        86,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Isolate::has_exception(
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext)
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        87,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->has_exception()".as_ptr(),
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
        Isolate::clear_exception(TestWithNativeContext::isolate(this as *const TestWithNativeContext));
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_syntax_error_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SyntaxError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 76)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 76), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 76), UniquePtrBackgroundCompileTaskTestSyntaxErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestSyntaxErrorTest>, UniquePtrBackgroundCompileTaskTestSyntaxErrorTest>(TestFactoryImpl::<BackgroundCompileTaskTestSyntaxErrorTest>::new_background_compile_task_test_syntax_error_test())).0) as *mut TestFactoryBase)
    };
}

impl BackgroundCompileTaskTestSyntaxErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestSyntaxErrorTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestSyntaxErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_SYNTAX_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestSyntaxErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestSyntaxErrorTestVtable {
        destroy: BackgroundCompileTaskTestSyntaxErrorTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestSyntaxErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestSyntaxErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileAndRunTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestCompileAndRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(RAW_SCRIPT.p() as *const i8, 128, js_parameter_count(0) as u16),
        );
        let f = TestWithNativeContext::run_js_external_one_byte_string_resource(
            this as *mut TestWithNativeContext,
            script as *mut ExternalOneByteStringResource,
        );
        let shared = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(f.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        106,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        BackgroundCompileTask::run_on_main_thread(
            task.arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        112,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        113,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        let value = cast::<TaggedObject, TaggedSmi, Smi, Object>(
            TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"f(100);".as_ptr()).deref_object(),
        );
        assert_true_3!(
            value.base.eq(Smi::from_int(160).base),
            c"../../test/unittests/tasks/background-compile-task-unittest.cc",
            c"value == Smi::FromInt(160)"
        );
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_and_run_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompileAndRun".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 92)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 92), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 92), UniquePtrBackgroundCompileTaskTestCompileAndRunTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestCompileAndRunTest>, UniquePtrBackgroundCompileTaskTestCompileAndRunTest>(TestFactoryImpl::<BackgroundCompileTaskTestCompileAndRunTest>::new_background_compile_task_test_compile_and_run_test())).0) as *mut TestFactoryBase)
    };
}

pub static RAW_SCRIPT: rt::Const<[i8; 129]> = rt::Const::new(rt::chars(b"function g() {\n  f = function(a) {\n        for (var i = 0; i < 3; i++) { a += 20; }\n        return a;\n      }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestCompileAndRunTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileAndRunTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestCompileAndRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_AND_RUN_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileAndRunTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestCompileAndRunTestVtable {
        destroy: BackgroundCompileTaskTestCompileAndRunTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestCompileAndRunTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestCompileAndRunTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileFailureTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestCompileFailureTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, raw_script = string::with_s(c"() { var a = ".as_ptr(), rt::zeroed!(allocator<i8>)));
        for _ in 0..10000i32 {
            // TODO(leszeks): Figure out a more "unit-test-y" way of forcing an analysis
            // failure than a binop stack overflow.

            // Alternate + and - to avoid n-ary operation nodes.
            string::add_assign_2(&raw mut raw_script, c"'x' + 'x' - ".as_ptr());
        }
        string::add_assign_2(&raw mut raw_script, c" 'x'; }".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                string::c_str(&raw const raw_script),
                rt::strlen(string::c_str(&raw const raw_script)),
                js_parameter_count(0) as u16,
            ),
        );
        let shared =
            create_shared_function_info(TestWithNativeContext::isolate(this as *const TestWithNativeContext), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        BackgroundCompileTask::run_on_main_thread(
            task.arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Isolate::has_exception(
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext)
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        139,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->has_exception()".as_ptr(),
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
        Isolate::clear_exception(TestWithNativeContext::isolate(this as *const TestWithNativeContext));
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_failure_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompileFailure".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 119)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 119), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 119), UniquePtrBackgroundCompileTaskTestCompileFailureTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestCompileFailureTest>, UniquePtrBackgroundCompileTaskTestCompileFailureTest>(TestFactoryImpl::<BackgroundCompileTaskTestCompileFailureTest>::new_background_compile_task_test_compile_failure_test())).0) as *mut TestFactoryBase)
    };
}

impl BackgroundCompileTaskTestCompileFailureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileFailureTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestCompileFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_FAILURE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileFailureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestCompileFailureTestVtable {
        destroy: BackgroundCompileTaskTestCompileFailureTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestCompileFailureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestCompileFailureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTask {
    pub base: Task,
    pub task: *mut BackgroundCompileTask,
    pub semaphore: *mut Semaphore,
}

impl CompileTask {
    #[inline]
    pub unsafe fn new(task: *mut BackgroundCompileTask, semaphore: *mut Semaphore) -> Self {
        let mut this = Self { base: Task::new(), task, semaphore };
        this.base.vptr = rt::table!(COMPILE_TASK_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CompileTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Task::destroy(this as *mut Task); }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        BackgroundCompileTask::run((*this).task);
        Semaphore::signal((*this).semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTaskVtable {
    pub destroy: unsafe fn(*mut CompileTask),
    pub delete: unsafe fn(*mut CompileTask),
    pub run: unsafe fn(*mut CompileTask),
}

pub static COMPILE_TASK_VTABLE: rt::Const<(rt::VTable<CompileTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileTaskVtable {
        destroy: CompileTask::destroy,
        delete: |p0| unsafe {
            CompileTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: CompileTask::run,
    },
},));

rt::forward!(CompileTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let raw_script: *const i8 = c"(a, b) {\n  var c = a + b;\n  function bar() { return b }\n  var d = { foo: 100, bar : bar() }\n  return bar;}".as_ptr();
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(raw_script, rt::strlen(raw_script), js_parameter_count(2) as u16),
        );
        let shared =
            create_shared_function_info(TestWithNativeContext::isolate(this as *const TestWithNativeContext), script);
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        rt::object!(semaphore = Semaphore::construct(0));
        rt::scoped!(unique_ptr<CompileTask, default_delete<CompileTask>>, background_task = make_unique::<CompileTask, unique_ptr<CompileTask, default_delete<CompileTask>>>(CompileTask::new(task.get(), semaphore)));
        Platform::post_task_on_worker_thread(
            V8::get_current_platform(),
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<CompileTask, default_delete<CompileTask>>,
                CompileTask,
            >(&raw mut background_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
        );
        Semaphore::wait(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        184,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        185,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_compile_on_background_thread_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CompileOnBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                162,
            ))
            .0,
            get_type_id_background_compile_task_test(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrBackgroundCompileTaskTestCompileOnBackgroundThreadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BackgroundCompileTaskTestCompileOnBackgroundThreadTest>,
                    UniquePtrBackgroundCompileTaskTestCompileOnBackgroundThreadTest,
                >(TestFactoryImpl::<
                    BackgroundCompileTaskTestCompileOnBackgroundThreadTest,
                >::new_background_compile_task_test_compile_on_background_thread_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTestCompileOnBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            rt::table!(BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest),
    pub setup:
        unsafe fn(*mut BackgroundCompileTaskTestCompileOnBackgroundThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_COMPILE_ON_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestCompileOnBackgroundThreadTestVtable {
        destroy: BackgroundCompileTaskTestCompileOnBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestCompileOnBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestCompileOnBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestEagerInnerFunctionsTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestEagerInnerFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(TEST_BODY_RAW_SCRIPT.p() as *const i8, 158, js_parameter_count(0) as u16),
        );
        let f = TestWithNativeContext::run_js_external_one_byte_string_resource(
            this as *mut TestWithNativeContext,
            script as *mut ExternalOneByteStringResource,
        );
        let shared = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(f.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        203,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        BackgroundCompileTask::run_on_main_thread(
            task.arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        210,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        let e = DirectHandle::<JSFunction>::from_handle(TestWithNativeContext::run_js_js_function(
            this as *mut TestWithNativeContext,
            c"f();".as_ptr(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        JSFunction::shared(e.arrow().arrow().arrow()).arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        214,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"e->shared()->is_compiled()".as_ptr(),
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
    }
}

pub static BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_eager_inner_functions_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EagerInnerFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 188)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 188), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 188), UniquePtrBackgroundCompileTaskTestEagerInnerFunctionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestEagerInnerFunctionsTest>, UniquePtrBackgroundCompileTaskTestEagerInnerFunctionsTest>(TestFactoryImpl::<BackgroundCompileTaskTestEagerInnerFunctionsTest>::new_background_compile_task_test_eager_inner_functions_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_RAW_SCRIPT: rt::Const<[i8; 159]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    // Simulate an eager IIFE with brackets.\n     var e = (function () { return 42; });\n    return e;\n  }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestEagerInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestEagerInnerFunctionsTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestEagerInnerFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_EAGER_INNER_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestEagerInnerFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestEagerInnerFunctionsTestVtable {
        destroy: BackgroundCompileTaskTestEagerInnerFunctionsTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestEagerInnerFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestEagerInnerFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestLazyInnerFunctionsTest {
    pub base: BackgroundCompileTaskTest,
}

impl BackgroundCompileTaskTestLazyInnerFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_BODY_RAW_SCRIPT.p() as *const i8,
                103,
                js_parameter_count(0) as u16,
            ),
        );
        let f = TestWithNativeContext::run_js_external_one_byte_string_resource(
            this as *mut TestWithNativeContext,
            script as *mut ExternalOneByteStringResource,
        );
        let shared = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(f.arrow().arrow().arrow()),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        231,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        rt::scoped!(unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>, task = unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::with_p(BackgroundCompileTaskTest::new_background_compile_task(this as *mut BackgroundCompileTaskTest, TestWithNativeContext::isolate(this as *const TestWithNativeContext), shared)));
        // There's already a task for this SFI.

        BackgroundCompileTask::run_on_main_thread(
            task.arrow(),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compiler::finalize_background_compile_task(
                        task.get(),
                        TestWithNativeContext::isolate(this as *const TestWithNativeContext),
                        ClearExceptionFlag::KEEP_EXCEPTION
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        239,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        240,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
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
        let e = DirectHandle::<JSFunction>::from_handle(TestWithNativeContext::run_js_js_function(
            this as *mut TestWithNativeContext,
            c"f();".as_ptr(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        JSFunction::shared(e.arrow().arrow().arrow()).arrow()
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/tasks/background-compile-task-unittest.cc"),
                        244,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"e->shared()->is_compiled()".as_ptr(),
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

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_background_compile_task_test_lazy_inner_functions_test_test_info() {
    *BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LazyInnerFunctions".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 217)).0, get_type_id_background_compile_task_test(), SuiteApiResolver::<BackgroundCompileTaskTest>::get_set_up_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 217), SuiteApiResolver::<BackgroundCompileTaskTest>::get_tear_down_case_or_suite_background_compile_task_test(c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(), 217), UniquePtrBackgroundCompileTaskTestLazyInnerFunctionsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BackgroundCompileTaskTestLazyInnerFunctionsTest>, UniquePtrBackgroundCompileTaskTestLazyInnerFunctionsTest>(TestFactoryImpl::<BackgroundCompileTaskTestLazyInnerFunctionsTest>::new_background_compile_task_test_lazy_inner_functions_test())).0) as *mut TestFactoryBase)
    };
}

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_TEST_BODY_RAW_SCRIPT: rt::Const<[i8; 104]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    function e() { return 42; };\n    return e;\n  }\n  return f;\n}\ng();"));

impl BackgroundCompileTaskTestLazyInnerFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackgroundCompileTaskTest::construct(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) = rt::table!(BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BackgroundCompileTaskTest::destroy(this as *mut BackgroundCompileTaskTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTestLazyInnerFunctionsTestVtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub set_up: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub tear_down: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub test_body: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest),
    pub setup: unsafe fn(*mut BackgroundCompileTaskTestLazyInnerFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_COMPILE_TASK_TEST_LAZY_INNER_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTestLazyInnerFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTestLazyInnerFunctionsTestVtable {
        destroy: BackgroundCompileTaskTestLazyInnerFunctionsTest::destroy,
        delete: |p0| unsafe {
            BackgroundCompileTaskTestLazyInnerFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundCompileTaskTestLazyInnerFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
