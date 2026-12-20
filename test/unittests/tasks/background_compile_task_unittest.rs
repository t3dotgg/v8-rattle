// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tasks/background-compile-task-unittest.cc

use crate::include::v8_platform::{Platform, Task, task_priority};
use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3921_63921, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b225_9b225, make_unique_T_712,
    unique_ptr_0c0d, unique_ptr_4ad9, unique_ptr_7192, unique_ptr_BackgroundCompileTask, unique_ptr_f60d,
    unique_ptr_f6c5,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{BackgroundCompileTask, Compiler};
use crate::src::common::globals::JSParameterCount;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::init::v8::V8;
use crate::src::logging::counters::Counters;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::lib::source_location::__Cr_source_location___impl_value_3a430;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BackgroundCompileTaskTest;
use crate::test_::unittests::test_helpers::{CreateSharedFunctionInfo, ScriptResource, SourceCharacterStreamForShared};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
    pub allocator_: *mut AccountingAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest),
    pub Setup: unsafe fn(*mut BackgroundCompileTaskTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_VTABLE: rt::Const<(rt::VTable<BackgroundCompileTaskTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompileTaskTest_vtable {
            destroy: BackgroundCompileTaskTest::dtor,
            delete: |p0| unsafe {
                BackgroundCompileTaskTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BackgroundCompileTaskTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const BackgroundCompileTaskTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocator_ =
            Isolate::allocator(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
            ));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() {
        rt::check!((*BackgroundCompileTaskTest_save_flags_.p()).is_null(), V8_Fatal, c"(save_flags_) == nullptr");
        let p_1 = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::ctor(p_1);
        *BackgroundCompileTaskTest_save_flags_.p() = p_1;
    }

    #[inline]
    pub unsafe fn TearDownTestSuite() {
        rt::check!(!(*BackgroundCompileTaskTest_save_flags_.p()).is_null(), V8_Fatal, c"(save_flags_) != nullptr");
        let p_1 = *BackgroundCompileTaskTest_save_flags_.p();
        if !p_1.is_null() {
            SaveFlags::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        *BackgroundCompileTaskTest_save_flags_.p() = std::ptr::null_mut::<SaveFlags>();
    }

    #[inline]
    pub unsafe fn NewBackgroundCompileTask(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        stack_size: usize,
    ) -> *mut BackgroundCompileTask {
        let p_1 = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
        BackgroundCompileTask::ctor(
            p_1,
            isolate,
            shared,
            SourceCharacterStreamForShared(
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
            ),
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate)),
            Counters::compile_function_on_background(Isolate::counters(isolate)),
            (*v8_flags.p()).stack_size.to_i32(),
        );
        p_1
    }
}

pub static BackgroundCompileTaskTest_save_flags_: rt::Global<*mut SaveFlags> =
    rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_Construct_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_Construct_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test),
    pub Setup: unsafe fn(*mut BackgroundCompileTaskTest_Construct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_Construct_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_Construct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_Construct_Test_vtable {
        destroy: BackgroundCompileTaskTest_Construct_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_Construct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_Construct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_Construct_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_Construct_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let shared = CreateSharedFunctionInfo(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            std::ptr::null_mut::<ScriptResource>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let _task =
            rt::scoped(unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
                this as *mut BackgroundCompileTaskTest,
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                shared,
                (*v8_flags.p()).stack_size.to_i32() as usize,
            )));
    }
}

pub static BackgroundCompileTaskTest_Construct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_Construct_Test_test_info_() {
    *BackgroundCompileTaskTest_Construct_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_3921_63921);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Construct".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        68,
                    );
                    t_2.live()
                },
                GetTypeId_BackgroundCompileTaskTest(),
                SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                    c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                    68,
                ),
                SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                    c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                    68,
                ),
                __Cr_unique_ptr_3921_63921::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_Construct_Test>>(
                        TestFactoryImpl::<BackgroundCompileTaskTest_Construct_Test>::internal_new_4a120(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BackgroundCompileTaskTest_Construct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_SyntaxError_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_SyntaxError_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test),
    pub Setup: unsafe fn(*mut BackgroundCompileTaskTest_SyntaxError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_SyntaxError_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_SyntaxError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_SyntaxError_Test_vtable {
        destroy: BackgroundCompileTaskTest_SyntaxError_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_SyntaxError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_SyntaxError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_SyntaxError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_SyntaxError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(c"^^^".as_ptr(), 3, JSParameterCount(0) as u16),
        );
        let shared = CreateSharedFunctionInfo(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            script,
        );
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        ));
        let _task = rt::guard(&raw mut task);
        BackgroundCompileTask::RunOnMainThread(
            task.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::has_exception(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->has_exception()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        Isolate::clear_exception(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>));
    }
}

pub static BackgroundCompileTaskTest_SyntaxError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_SyntaxError_Test_test_info_() {
    *BackgroundCompileTaskTest_SyntaxError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SyntaxError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                76,
            ),
            unique_ptr_f6c5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_SyntaxError_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_SyntaxError_Test>::internal_new_26bf4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_SyntaxError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileAndRun_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileAndRun_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test),
    pub Setup: unsafe fn(*mut BackgroundCompileTaskTest_CompileAndRun_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_CompileAndRun_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_CompileAndRun_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_CompileAndRun_Test_vtable {
        destroy: BackgroundCompileTaskTest_CompileAndRun_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_CompileAndRun_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_CompileAndRun_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_CompileAndRun_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_CompileAndRun_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                BackgroundCompileTaskTest_CompileAndRun_Test_TestBody_raw_script.p() as *const i8,
                128,
                JSParameterCount(0) as u16,
            ),
        );
        let f = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS_JSFunction(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            script as *mut String__ExternalOneByteStringResource,
        );
        let shared = internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        ));
        let _task = rt::guard(&raw mut task);
        BackgroundCompileTask::RunOnMainThread(
            task.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let value = Cast_Smi_Object_Tagged(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS::<
                Object,
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>, c"f(100);".as_ptr())
            .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(value.base.op_eq::<1>(Smi::FromInt(160).base)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value == Smi::FromInt(160)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
    }
}

pub static BackgroundCompileTaskTest_CompileAndRun_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_CompileAndRun_Test_test_info_() {
    *BackgroundCompileTaskTest_CompileAndRun_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ad9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileAndRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_4ad9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_CompileAndRun_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_CompileAndRun_Test>::internal_new_ce6e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_CompileAndRun_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

pub static BackgroundCompileTaskTest_CompileAndRun_Test_TestBody_raw_script: rt::Const<[i8; 129]> = rt::Const::new(rt::chars(b"function g() {\n  f = function(a) {\n        for (var i = 0; i < 3; i++) { a += 20; }\n        return a;\n      }\n  return f;\n}\ng();"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileFailure_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileFailure_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test),
    pub Setup: unsafe fn(*mut BackgroundCompileTaskTest_CompileFailure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_CompileFailure_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_CompileFailure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_CompileFailure_Test_vtable {
        destroy: BackgroundCompileTaskTest_CompileFailure_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_CompileFailure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_CompileFailure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_CompileFailure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_CompileFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(raw_script, basic_string<i8>);
        <basic_string<i8>>::ctor_0(raw_script, c"() { var a = ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _raw_script = rt::guard(raw_script);
        for _ in 0..10000i32 {
            // TODO(leszeks): Figure out a more "unit-test-y" way of forcing an analysis
            // failure than a binop stack overflow.

            // Alternate + and - to avoid n-ary operation nodes.
            <basic_string<i8>>::op_add_assign_i8_ptr(raw_script, c"'x' + 'x' - ".as_ptr());
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(raw_script, c" 'x'; }".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                <basic_string<i8>>::__Cr_c_str_const_e0295(raw_script),
                rt::strlen(<basic_string<i8>>::__Cr_c_str_const_e0295(raw_script)),
                JSParameterCount(0) as u16,
            ),
        );
        let shared = CreateSharedFunctionInfo(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            script,
        );
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            100,
        ));
        let _task = rt::guard(&raw mut task);
        BackgroundCompileTask::RunOnMainThread(
            task.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::has_exception(WithInternalIsolateMixin::<
                    WithContextMixin<TestWithIsolate>,
                >::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                ))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->has_exception()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        Isolate::clear_exception(WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>));
    }
}

pub static BackgroundCompileTaskTest_CompileFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_CompileFailure_Test_test_info_() {
    *BackgroundCompileTaskTest_CompileFailure_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f60d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_f60d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_CompileFailure_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_CompileFailure_Test>::internal_new_ef8f2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_CompileFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTask {
    pub base: Task,
    pub task_: *mut BackgroundCompileTask,
    pub semaphore_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTask_vtable {
    pub destroy: unsafe fn(*mut CompileTask),
    pub delete: unsafe fn(*mut CompileTask),
    pub Run: unsafe fn(*mut CompileTask),
}

pub static CompileTask_VTABLE: rt::Const<(rt::VTable<CompileTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileTask_vtable {
        destroy: CompileTask::dtor,
        delete: |p0| unsafe {
            CompileTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: CompileTask::Run,
    },
},));

impl CompileTask {
    #[inline]
    pub unsafe fn new(task: *mut BackgroundCompileTask, semaphore: *mut Semaphore) -> Self {
        let mut this = Self { base: Task::new(), task_: task, semaphore_: semaphore };
        this.base.vptr = &raw const CompileTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Task::dtor(this as *mut Task); }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        BackgroundCompileTask::Run((*this).task_);
        Semaphore::Signal((*this).semaphore_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileOnBackgroundThread_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut BackgroundCompileTaskTest_CompileOnBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_vtable {
        destroy: BackgroundCompileTaskTest_CompileOnBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_CompileOnBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_CompileOnBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_CompileOnBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let raw_script: *const i8 = c"(a, b) {\n  var c = a + b;\n  function bar() { return b }\n  var d = { foo: 100, bar : bar() }\n  return bar;}".as_ptr();
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(raw_script, rt::strlen(raw_script), JSParameterCount(2) as u16),
        );
        let shared = CreateSharedFunctionInfo(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            script,
        );
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        ));
        let _task = rt::guard(&raw mut task);
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        let mut background_task = make_unique_T_712::<CompileTask>(CompileTask::new(task.get(), semaphore));
        let _background_task = rt::guard(&raw mut background_task);
        Platform::PostTaskOnWorkerThread(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<CompileTask>(&raw mut background_task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a430.p() }),
        );
        Semaphore::Wait(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
    }
}

pub static BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_test_info_() {
    *BackgroundCompileTaskTest_CompileOnBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c0d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileOnBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_0c0d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_CompileOnBackgroundThread_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_CompileOnBackgroundThread_Test>::internal_new_ba0eb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_CompileOnBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_EagerInnerFunctions_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_EagerInnerFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test),
    pub Setup:
        unsafe fn(*mut BackgroundCompileTaskTest_EagerInnerFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_EagerInnerFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_EagerInnerFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_EagerInnerFunctions_Test_vtable {
        destroy: BackgroundCompileTaskTest_EagerInnerFunctions_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_EagerInnerFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_EagerInnerFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_EagerInnerFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_EagerInnerFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                BackgroundCompileTaskTest_EagerInnerFunctions_Test_TestBody_raw_script.p() as *const i8,
                158,
                JSParameterCount(0) as u16,
            ),
        );
        let f = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS_JSFunction(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            script as *mut String__ExternalOneByteStringResource,
        );
        let shared = internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        203,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        ));
        let _task = rt::guard(&raw mut task);
        BackgroundCompileTask::RunOnMainThread(
            task.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let e =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
                WithContextMixin<TestWithIsolate>,
            >::RunJS::<JSFunction, WithDefaultPlatformMixin<Test>, 0>(
                this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                c"f();".as_ptr(),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    JSFunction::shared(e.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"e->shared()->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
    }
}

pub static BackgroundCompileTaskTest_EagerInnerFunctions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_EagerInnerFunctions_Test_test_info_() {
    *BackgroundCompileTaskTest_EagerInnerFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7192);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EagerInnerFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_7192::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_EagerInnerFunctions_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_EagerInnerFunctions_Test>::internal_new_4731f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_EagerInnerFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

pub static BackgroundCompileTaskTest_EagerInnerFunctions_Test_TestBody_raw_script: rt::Const<[i8; 159]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    // Simulate an eager IIFE with brackets.\n     var e = (function () { return 42; });\n    return e;\n  }\n  return f;\n}\ng();"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_LazyInnerFunctions_Test {
    pub base: BackgroundCompileTaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTaskTest_LazyInnerFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test),
    pub delete: unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test),
    pub SetUp: unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test),
    pub TearDown: unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test),
    pub TestBody: unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test),
    pub Setup:
        unsafe fn(*mut BackgroundCompileTaskTest_LazyInnerFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackgroundCompileTaskTest_LazyInnerFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<BackgroundCompileTaskTest_LazyInnerFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundCompileTaskTest_LazyInnerFunctions_Test_vtable {
        destroy: BackgroundCompileTaskTest_LazyInnerFunctions_Test::dtor,
        delete: |p0| unsafe {
            BackgroundCompileTaskTest_LazyInnerFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackgroundCompileTaskTest_LazyInnerFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackgroundCompileTaskTest_LazyInnerFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackgroundCompileTaskTest::ctor(this as *mut BackgroundCompileTaskTest);
        *(this as *mut *const rt::Table) =
            &raw const BackgroundCompileTaskTest_LazyInnerFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                BackgroundCompileTaskTest_LazyInnerFunctions_Test_TestBody_raw_script.p() as *const i8,
                103,
                JSParameterCount(0) as u16,
            ),
        );
        let f = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::RunJS_JSFunction(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            script as *mut String__ExternalOneByteStringResource,
        );
        let shared = internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        let mut task = unique_ptr_BackgroundCompileTask::new_165(BackgroundCompileTaskTest::NewBackgroundCompileTask(
            this as *mut BackgroundCompileTaskTest,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            shared,
            (*v8_flags.p()).stack_size.to_i32() as usize,
        ));
        let _task = rt::guard(&raw mut task);
        // There's already a task for this SFI.

        BackgroundCompileTask::RunOnMainThread(
            task.op_arrow(),
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compiler::FinalizeBackgroundCompileTask(
                    task.get(),
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                    Compiler::KEEP_EXCEPTION,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        239,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"Compiler::FinalizeBackgroundCompileTask( task.get(), isolate(), Compiler::KEEP_EXCEPTION)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    shared.internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let e =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
                WithContextMixin<TestWithIsolate>,
            >::RunJS::<JSFunction, WithDefaultPlatformMixin<Test>, 0>(
                this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                c"f();".as_ptr(),
            ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    JSFunction::shared(e.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"e->shared()->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
    }
}

pub static BackgroundCompileTaskTest_LazyInnerFunctions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackgroundCompileTaskTest_LazyInnerFunctions_Test_test_info_() {
    *BackgroundCompileTaskTest_LazyInnerFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b225_9b225);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BackgroundCompileTaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazyInnerFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_BackgroundCompileTaskTest(),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_44e76(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<BackgroundCompileTaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_bcb35(
                c"../../test/unittests/tasks/background-compile-task-unittest.cc".as_ptr(),
                217,
            ),
            __Cr_unique_ptr_b225_9b225::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackgroundCompileTaskTest_LazyInnerFunctions_Test>>(
                    TestFactoryImpl::<BackgroundCompileTaskTest_LazyInnerFunctions_Test>::internal_new_52f15(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundCompileTaskTest_LazyInnerFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackgroundCompileTaskTest::dtor(this as *mut BackgroundCompileTaskTest); }
}

pub static BackgroundCompileTaskTest_LazyInnerFunctions_Test_TestBody_raw_script: rt::Const<[i8; 104]> = rt::Const::new(rt::chars(b"function g() {\n  f = function() {\n    function e() { return 42; };\n    return e;\n  }\n  return f;\n}\ng();"));
